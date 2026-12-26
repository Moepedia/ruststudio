//! Roblox Luau engine — full Instance API integration.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Function, Lua, MetaMethod, UserData, Value as LuaValue};
use rbx_core::{InstanceId, Scene, Value, Vector3};

pub type SceneRef = Rc<RefCell<Scene>>;

#[derive(Clone, Copy)]
struct InstanceHandle(InstanceId);

impl UserData for InstanceHandle {
    fn add_methods<'lua, M: mlua::UserDataMethods<'lua, Self>>(methods: &mut M) {
        // __index: property getter
        methods.add_meta_method(MetaMethod::Index, |lua, this, key: String| {
            let scene_ref: SceneRef = lua.app_data_ref::<SceneRef>()
                .ok_or_else(|| mlua::Error::RuntimeError("Scene not available".to_string()))?
                .clone();
            
            let scene = scene_ref.borrow();
            let inst = scene.get(this.0)
                .ok_or_else(|| mlua::Error::RuntimeError("Instance no longer exists".to_string()))?;
            
            match key.as_str() {
                "Name" => Ok(LuaValue::String(lua.create_string(&inst.name)?)),
                "ClassName" => Ok(LuaValue::String(lua.create_string(&inst.class_name)?)),
                "Parent" => {
                    if let Some(parent_id) = inst.parent {
                        Ok(LuaValue::UserData(lua.create_userdata(InstanceHandle(parent_id))?))
                    } else {
                        Ok(LuaValue::Nil)
                    }
                }
                _ => {
                    // Try to get from properties
                    if let Some(value) = inst.properties.get(&key) {
                        value_to_lua(lua, value)
                    } else {
                        Ok(LuaValue::Nil)
                    }
                }
            }
        });
        
        // __newindex: property setter
        methods.add_meta_method_mut(MetaMethod::NewIndex, |lua, this, (key, value): (String, LuaValue)| {
            let scene_ref: SceneRef = lua.app_data_ref::<SceneRef>()
                .ok_or_else(|| mlua::Error::RuntimeError("Scene not available".to_string()))?
                .clone();
            
            let mut scene = scene_ref.borrow_mut();
            
            match key.as_str() {
                "Name" => {
                    if let LuaValue::String(s) = value {
                        scene.set_property(this.0, "Name", Value::String(s.to_string_lossy().to_string()));
                    }
                }
                "Parent" => {
                    let parent_id = match value {
                        LuaValue::Nil => None,
                        LuaValue::UserData(ud) => {
                            Some(ud.borrow::<InstanceHandle>()?.0)
                        }
                        _ => return Err(mlua::Error::RuntimeError("Parent must be an Instance or nil".to_string())),
                    };
                    scene.set_parent(this.0, parent_id);
                }
                _ => {
                    let rbx_value = lua_to_value(lua, value)?;
                    scene.set_property(this.0, &key, rbx_value);
                }
            }
            Ok(())
        });
        
        // GetChildren()
        methods.add_method("GetChildren", |lua, _this, ()| {
            let scene_ref: SceneRef = lua.app_data_ref::<SceneRef>()
                .ok_or_else(|| mlua::Error::RuntimeError("Scene not available".to_string()))?
                .clone();
            
            let scene = scene_ref.borrow();
            let children = scene.children_of(_this.0);
            
            let result = lua.create_table()?;
            for (i, child_id) in children.iter().enumerate() {
                result.set(i + 1, lua.create_userdata(InstanceHandle(*child_id))?)?;
            }
            Ok(result)
        });
        
        // FindFirstChild(name)
        methods.add_method("FindFirstChild", |lua, this, name: String| {
            let scene_ref: SceneRef = lua.app_data_ref::<SceneRef>()
                .ok_or_else(|| mlua::Error::RuntimeError("Scene not available".to_string()))?
                .clone();
            
            let scene = scene_ref.borrow();
            if let Some(child_id) = scene.find_child(this.0, &name) {
                Ok(LuaValue::UserData(lua.create_userdata(InstanceHandle(child_id))?))
            } else {
                Ok(LuaValue::Nil)
            }
        });
        
        // Destroy()
        methods.add_method("Destroy", |lua, _this, ()| {
            let scene_ref: SceneRef = lua.app_data_ref::<SceneRef>()
                .ok_or_else(|| mlua::Error::RuntimeError("Scene not available".to_string()))?
                .clone();
            
            let mut scene = scene_ref.borrow_mut();
            scene.remove(_this.0);
            Ok(())
        });
        
        // IsA(className)
        methods.add_method("IsA", |lua, this, class_name: String| {
            let scene_ref: SceneRef = lua.app_data_ref::<SceneRef>()
                .ok_or_else(|| mlua::Error::RuntimeError("Scene not available".to_string()))?
                .clone();
            
            let scene = scene_ref.borrow();
            Ok(scene.is_a(this.0, &class_name))
        });
    }
}

// Convert rbx_core::Value to mlua::Value
fn value_to_lua<'lua>(lua: &'lua Lua, value: &Value) -> mlua::Result<LuaValue<'lua>> {
    match value {
        Value::Nil => Ok(LuaValue::Nil),
        Value::Bool(b) => Ok(LuaValue::Boolean(*b)),
        Value::Number(n) => Ok(LuaValue::Number(*n)),
        Value::String(s) => Ok(LuaValue::String(lua.create_string(s)?)),
        Value::Instance(id) => Ok(LuaValue::UserData(lua.create_userdata(InstanceHandle(*id))?)),
        Value::Vector3(v) => {
            let t = lua.create_table()?;
            t.set("X", v[0])?;
            t.set("Y", v[1])?;
            t.set("Z", v[2])?;
            Ok(LuaValue::Table(t))
        }
        Value::Color3(c) => {
            let t = lua.create_table()?;
            t.set("R", c[0])?;
            t.set("G", c[1])?;
            t.set("B", c[2])?;
            Ok(LuaValue::Table(t))
        }
        _ => Ok(LuaValue::Nil), // Other types not implemented yet
    }
}

// Convert mlua::Value to rbx_core::Value
fn lua_to_value<'lua>(lua: &'lua Lua, value: LuaValue<'lua>) -> mlua::Result<Value> {
    match value {
        LuaValue::Nil => Ok(Value::Nil),
        LuaValue::Boolean(b) => Ok(Value::Bool(b)),
        LuaValue::Integer(i) => Ok(Value::Number(i as f64)),
        LuaValue::Number(n) => Ok(Value::Number(n)),
        LuaValue::String(s) => Ok(Value::String(s.to_string_lossy().to_string())),
        LuaValue::UserData(ud) => {
            if let Ok(handle) = ud.borrow::<InstanceHandle>() {
                Ok(Value::Instance(handle.0))
            } else {
                Ok(Value::Nil)
            }
        }
        LuaValue::Table(t) => {
            // Check if it's a Vector3
            if let (Ok(x), Ok(y), Ok(z)) = (t.get::<_, f32>("X"), t.get::<_, f32>("Y"), t.get::<_, f32>("Z")) {
                return Ok(Value::Vector3([x, y, z]));
            }
            // Check if it's a Color3
            if let (Ok(r), Ok(g), Ok(b)) = (t.get::<_, f32>("R"), t.get::<_, f32>("G"), t.get::<_, f32>("B")) {
                return Ok(Value::Color3([r, g, b]));
            }
            Ok(Value::Nil)
        }
        _ => Ok(Value::Nil),
    }
}

pub struct LuauEngine {
    lua: Lua,
    scene: SceneRef,
    logs: Rc<RefCell<Vec<String>>>,
}

#[derive(Clone, Debug)]
pub enum ScriptError {
    Lua(String),
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScriptError::Lua(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ScriptError {}

impl From<mlua::Error> for ScriptError {
    fn from(e: mlua::Error) -> Self {
        ScriptError::Lua(e.to_string())
    }
}

impl LuauEngine {
    pub fn new(scene: SceneRef) -> Result<Self, ScriptError> {
        let lua = Lua::new();
        let logs = Rc::new(RefCell::new(Vec::new()));

        let engine = LuauEngine {
            lua,
            scene: scene.clone(),
            logs: logs.clone(),
        };

        // Store scene in Lua app data for userdata methods to access
        engine.lua.set_app_data(scene.clone());
        engine.setup_globals()?;
        Ok(engine)
    }

    pub fn from_scene(scene: Scene) -> Result<(Self, SceneRef), ScriptError> {
        let scene_ref = Rc::new(RefCell::new(scene));
        let engine = LuauEngine::new(scene_ref.clone())?;
        Ok((engine, scene_ref))
    }

    pub fn logs(&self) -> Vec<String> {
        self.logs.borrow().clone()
    }

    pub fn scene_ref(&self) -> SceneRef {
        self.scene.clone()
    }

    fn setup_globals(&self) -> Result<(), ScriptError> {
        let globals = self.lua.globals();
        let logs = self.logs.clone();

        // print / warn / error
        let logs_print = logs.clone();
        let print = self.lua.create_function(move |_, args: mlua::MultiValue| {
            let msg = args
                .iter()
                .map(|v| match v {
                    LuaValue::Nil => "nil".to_string(),
                    LuaValue::Boolean(b) => b.to_string(),
                    LuaValue::Integer(i) => i.to_string(),
                    LuaValue::Number(n) => n.to_string(),
                    LuaValue::String(s) => s.to_string_lossy().to_string(),
                    LuaValue::Table(t) => {
                        // Try to format Vector3
                        if let (Ok(x), Ok(y), Ok(z)) = (
                            t.get::<_, f32>("X"), 
                            t.get::<_, f32>("Y"), 
                            t.get::<_, f32>("Z")
                        ) {
                            format!("{}, {}, {}", x, y, z)
                        } else {
                            "[table]".to_string()
                        }
                    }
                    _ => "[object]".to_string(),
                })
                .collect::<Vec<_>>()
                .join("\t");
            logs_print.borrow_mut().push(format!("[print] {msg}"));
            Ok(())
        })?;
        globals.set("print", print)?;

        let logs_warn = logs.clone();
        let warn = self.lua.create_function(move |_, args: mlua::MultiValue| {
            let msg = args.iter().map(|_| "?").collect::<Vec<_>>().join("\t");
            logs_warn.borrow_mut().push(format!("[warn] {msg}"));
            Ok(())
        })?;
        globals.set("warn", warn)?;

        let logs_error = logs.clone();
        let error = self.lua.create_function(move |_, msg: String| {
            logs_error.borrow_mut().push(format!("[error] {msg}"));
            Err::<(), mlua::Error>(mlua::Error::RuntimeError(msg))
        })?;
        globals.set("error", error)?;

        // typeof
        let typeof_fn = self.lua.create_function(|_, v: LuaValue| {
            let name = match v {
                LuaValue::Nil => "nil",
                LuaValue::Boolean(_) => "boolean",
                LuaValue::Integer(_) | LuaValue::Number(_) => "number",
                LuaValue::String(_) => "string",
                LuaValue::Table(_) => "table",
                LuaValue::Function(_) => "function",
                LuaValue::UserData(_) => "Instance",
                _ => "unknown",
            };
            Ok(name.to_string())
        })?;
        globals.set("typeof", typeof_fn)?;

        // Instance.new
        let scene_ref = self.scene.clone();
        let instance_new = self.lua.create_function(move |lua, (class, parent): (String, mlua::Value)| {
            let mut scene = scene_ref.borrow_mut();
            let parent_id = if let LuaValue::UserData(ud) = parent {
                ud.borrow::<InstanceHandle>().ok().map(|h| h.0)
            } else {
                None
            };
            let id = scene.create(&class, &class, parent_id);
            lua.create_userdata(InstanceHandle(id))
        })?;
        let instance_tbl = self.lua.create_table()?;
        instance_tbl.set("new", instance_new)?;
        globals.set("Instance", instance_tbl)?;

        // Vector3.new, Color3.new, etc.
        let v3_new = self.lua.create_function(|lua, (x, y, z): (f32, f32, f32)| {
            let t = lua.create_table()?;
            t.set("X", x)?; t.set("Y", y)?; t.set("Z", z)?;
            t.set("Magnitude", ((x*x + y*y + z*z) as f32).sqrt())?;
            Ok(t)
        })?;
        let v3_tbl = self.lua.create_table()?;
        v3_tbl.set("new", v3_new)?;
        globals.set("Vector3", v3_tbl)?;

        let c3_new = self.lua.create_function(|lua, (r, g, b): (f32, f32, f32)| {
            let t = lua.create_table()?;
            t.set("R", r)?; t.set("G", g)?; t.set("B", b)?;
            Ok(t)
        })?;
        let c3_tbl = self.lua.create_table()?;
        c3_tbl.set("new", c3_new)?;
        globals.set("Color3", c3_tbl)?;

        // task.wait, task.spawn
        let task_tbl = self.lua.create_table()?;
        task_tbl.set("wait", self.lua.create_function(|_, _: Option<f32>| Ok(()))?)?;
        task_tbl.set("spawn", self.lua.create_function(|_, f: Function| {
            f.call::<_, ()>(())?;
            Ok(())
        })?)?;
        globals.set("task", task_tbl)?;

        // game object with GetService
        let scene_ref = self.scene.clone();
        let get_service = self.lua.create_function(move |lua, (_game, service_name): (LuaValue, String)| {
            let scene = scene_ref.borrow();
            if let Some(service_id) = scene.get_service(&service_name) {
                Ok(LuaValue::UserData(lua.create_userdata(InstanceHandle(service_id))?))
            } else {
                Err(mlua::Error::RuntimeError(format!("Service {} not found", service_name)))
            }
        })?;
        
        let game = self.lua.create_table()?;
        game.set("GetService", get_service)?;
        globals.set("game", game)?;

        // workspace - get actual Workspace service
        let scene = self.scene.borrow();
        if let Some(workspace_id) = scene.get_service("Workspace") {
            let workspace_handle = self.lua.create_userdata(InstanceHandle(workspace_id))?;
            globals.set("workspace", workspace_handle)?;
        } else {
            globals.set("workspace", self.lua.create_table()?)?;
        }

        Ok(())
    }

    pub fn execute(&self, code: &str) -> Result<String, ScriptError> {
        let result = self.lua.load(code).eval::<LuaValue>()?;
        Ok(format!("{:?}", result))
    }

    pub fn eval_number(&self, code: &str) -> Result<f64, ScriptError> {
        Ok(self.lua.load(code).eval::<f64>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() -> Result<(), Box<dyn std::error::Error>> {
        let scene = Scene::with_services();
        let (engine, _) = LuauEngine::from_scene(scene)?;
        engine.execute("print('hello')")?;
        let logs = engine.logs();
        assert!(!logs.is_empty());
        Ok(())
    }

    #[test]
    fn test_math() -> Result<(), Box<dyn std::error::Error>> {
        let scene = Scene::with_services();
        let (engine, _) = LuauEngine::from_scene(scene)?;
        let result = engine.eval_number("return 2 + 3")?;
        assert_eq!(result, 5.0);
        Ok(())
    }

    #[test]
    fn test_vector3() -> Result<(), Box<dyn std::error::Error>> {
        let scene = Scene::with_services();
        let (engine, _) = LuauEngine::from_scene(scene)?;
        engine.execute("local v = Vector3.new(1, 2, 3); print(v.X)")?;
        Ok(())
    }
}
