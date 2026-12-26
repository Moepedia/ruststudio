//! Shared runtime state for the scripting engine.
//!
//! All state lives behind `Rc<EngineState>` with interior mutability. Callbacks never hold a
//! `RefCell` borrow while invoking Lua code, so scripts can freely re-enter the `Scene`.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use mlua::{Function, Lua, RegistryKey, Value as LuaValue};
use rbx_core::{InstanceId, Scene, Value as RbxValue};

use crate::datatypes::{
    BrickColorUd, CFrameUd, Color3Ud, EnumItemUd, UDim2Ud, UDimUd, Vector2Ud, Vector3Ud,
};
use crate::instance::{ConnectionUd, EventUd, InstanceUd};
use crate::ScriptValue;

pub type StateRef = Rc<EngineState>;

/// A stored event connection (the Lua function lives in the Lua registry).
pub struct EventConn {
    pub key: RegistryKey,
    pub once: bool,
}

/// Runtime state shared between all Rust userdata/callbacks and the `ScriptEngine`.
pub struct EngineState {
    pub scene: Rc<RefCell<Scene>>,
    /// (instance id, event name) -> connection ids
    events: RefCell<HashMap<(InstanceId, String), Vec<u64>>>,
    /// connection id -> registered Lua function
    conns: RefCell<HashMap<u64, EventConn>>,
    next_conn: Cell<u64>,
    /// Instance attributes (kept in memory, separate from the Scene property map).
    pub attributes: RefCell<HashMap<(InstanceId, String), RbxValue>>,
    /// Captured `print` / `warn` output.
    logs: RefCell<Vec<String>>,
    /// Simulated (non-sleeping) clock used by `task.wait` and friends.
    clock: Cell<f64>,
}

impl EngineState {
    pub fn new(scene: Rc<RefCell<Scene>>) -> Self {
        EngineState {
            scene,
            events: RefCell::new(HashMap::new()),
            conns: RefCell::new(HashMap::new()),
            next_conn: Cell::new(1),
            attributes: RefCell::new(HashMap::new()),
            logs: RefCell::new(Vec::new()),
            clock: Cell::new(0.0),
        }
    }

    pub fn log(&self, line: String) {
        self.logs.borrow_mut().push(line);
    }

    pub fn logs_snapshot(&self) -> Vec<String> {
        self.logs.borrow().clone()
    }

    pub fn clear_logs(&self) {
        self.logs.borrow_mut().clear();
    }

    pub fn clock(&self) -> f64 {
        self.clock.get()
    }

    /// Advance the simulated clock by `sec` (negative values are clamped to 0) and return it.
    pub fn advance_clock(&self, sec: f64) -> f64 {
        let dt = if sec.is_finite() && sec > 0.0 { sec } else { 0.0 };
        self.clock.set(self.clock.get() + dt);
        dt
    }

    /// Returns the service with `name`, creating it under the scene root if missing.
    pub fn ensure_service(&self, name: &str) -> InstanceId {
        let mut scene = self.scene.borrow_mut();
        if let Some(id) = scene.get_service(name) {
            if scene.get(id).is_some() {
                return id;
            }
        }
        let root = scene.root;
        if let Some(existing) = scene.find_child(root, name) {
            return existing;
        }
        scene.create(name, name, Some(root))
    }

    /// Returns the Workspace service, creating it if necessary.
    pub fn ensure_workspace(&self) -> InstanceId {
        self.ensure_service("Workspace")
    }

    pub fn add_connection(&self, id: InstanceId, event: &str, key: RegistryKey, once: bool) -> u64 {
        let cid = self.next_conn.get();
        self.next_conn.set(cid + 1);
        self.conns.borrow_mut().insert(cid, EventConn { key, once });
        self.events
            .borrow_mut()
            .entry((id, event.to_string()))
            .or_default()
            .push(cid);
        cid
    }

    fn remove_from_event_index(&self, event: &str, cid: u64) {
        let mut events = self.events.borrow_mut();
        for (key, list) in events.iter_mut() {
            if key.1 == event {
                list.retain(|x| *x != cid);
            }
        }
        events.retain(|_, list| !list.is_empty());
    }

    pub fn is_connected(&self, cid: u64) -> bool {
        self.conns.borrow().contains_key(&cid)
    }

    pub fn disconnect(&self, lua: &Lua, cid: u64) {
        let removed = self.conns.borrow_mut().remove(&cid);
        if let Some(conn) = removed {
            self.remove_from_event_index("Changed", cid);
            let _ = lua.remove_registry_value(conn.key);
        }
    }

    /// Fire the `.Changed` event on `id` with the property name. Callback errors are captured in
    /// the log and never propagate out of a property assignment (matching Roblox behaviour).
    pub fn fire_changed(self: &Rc<Self>, lua: &Lua, id: InstanceId, prop: &str) {
        let ids = self
            .events
            .borrow()
            .get(&(id, "Changed".to_string()))
            .cloned()
            .unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        for cid in ids {
            // Extract the Lua function, dropping the RefCell borrow before calling Lua.
            let func: Option<Function> = {
                let mut conns = self.conns.borrow_mut();
                match conns.get(&cid) {
                    Some(conn) => {
                        if conn.once {
                            let conn = conns.remove(&cid).unwrap();
                            drop(conns);
                            self.remove_from_event_index("Changed", cid);
                            let f = lua.registry_value::<Function>(&conn.key).ok();
                            let _ = lua.remove_registry_value(conn.key);
                            f
                        } else {
                            lua.registry_value::<Function>(&conn.key).ok()
                        }
                    }
                    None => None,
                }
            };
            let Some(func) = func else { continue };
            // Roblox signals pass only the event arguments (for `.Changed`: the property name).
            let prop_value = match lua.create_string(prop) {
                Ok(s) => LuaValue::String(s),
                Err(_) => LuaValue::Nil,
            };
            if let Err(err) = func.call::<()>(prop_value) {
                self.log(format!("[event error] {err}"));
            }
        }
    }

    /// Remove all event connections attached to any of the given instances.
    pub fn cleanup_events(&self, lua: &Lua, ids: &[InstanceId]) {
        let mut to_remove = Vec::new();
        {
            let mut events = self.events.borrow_mut();
            for id in ids {
                if let Some(list) = events.remove(&(*id, "Changed".to_string())) {
                    to_remove.extend(list);
                }
            }
        }
        if to_remove.is_empty() {
            return;
        }
        let mut conns = self.conns.borrow_mut();
        for cid in to_remove {
            if let Some(conn) = conns.remove(&cid) {
                let _ = lua.remove_registry_value(conn.key);
            }
        }
    }
}

pub fn get_state(lua: &Lua) -> StateRef {
    lua.app_data_ref::<StateRef>()
        .map(|r| (*r).clone())
        .expect("rbx-script: engine state not installed in Lua app data")
}

pub fn install_state(lua: &Lua, state: &StateRef) {
    lua.set_app_data(state.clone());
}

pub fn create_instance_ud(
    lua: &Lua,
    state: &StateRef,
    id: InstanceId,
) -> mlua::Result<mlua::AnyUserData> {
    lua.create_userdata(InstanceUd {
        state: state.clone(),
        id,
    })
}

pub fn create_event_ud(
    lua: &Lua,
    state: &StateRef,
    id: InstanceId,
) -> mlua::Result<mlua::AnyUserData> {
    lua.create_userdata(EventUd {
        state: state.clone(),
        id,
    })
}

pub fn create_connection_ud(
    lua: &Lua,
    state: &StateRef,
    cid: u64,
) -> mlua::Result<mlua::AnyUserData> {
    lua.create_userdata(ConnectionUd {
        state: state.clone(),
        cid,
    })
}

// ---------------------------------------------------------------------------------------------
// Value conversion helpers
// ---------------------------------------------------------------------------------------------

/// Format a Lua number the way `tostring` would (integers without a trailing `.0`).
pub fn format_number(n: f64) -> String {
    if n.is_nan() {
        return "nan".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// Roblox-ish `tostring` for any Lua value (uses Lua's own `tostring` for tables/userdata).
pub fn lua_tostring(lua: &Lua, value: &LuaValue) -> String {
    match value {
        LuaValue::Nil => "nil".to_string(),
        LuaValue::Boolean(b) => b.to_string(),
        LuaValue::Integer(i) => i.to_string(),
        LuaValue::Number(n) => format_number(*n),
        LuaValue::String(s) => s.to_string_lossy(),
        _ => lua
            .globals()
            .get::<Function>("tostring")
            .and_then(|f| f.call::<mlua::LuaString>(value.clone()))
            .map(|s| s.to_string_lossy())
            .unwrap_or_else(|_| format!("{value:?}")),
    }
}

pub fn parse_enum_string(s: &str) -> Option<(String, String)> {
    let rest = s.strip_prefix("Enum.")?;
    let (a, b) = rest.split_once('.')?;
    if a.is_empty() || b.is_empty() || b.contains('.') {
        return None;
    }
    Some((a.to_string(), b.to_string()))
}

/// Convert a `rbx_core::Value` stored in the Scene into a Lua value.
pub fn rbx_to_lua(lua: &Lua, state: &StateRef, value: &RbxValue) -> mlua::Result<LuaValue> {
    Ok(match value {
        RbxValue::Nil => LuaValue::Nil,
        RbxValue::Bool(b) => LuaValue::Boolean(*b),
        RbxValue::Number(n) => {
            if n.is_finite() && *n == n.trunc() && n.abs() < 9e15 {
                LuaValue::Integer(*n as i64)
            } else {
                LuaValue::Number(*n)
            }
        }
        RbxValue::String(s) => {
            if let Some((enum_name, item_name)) = parse_enum_string(s) {
                LuaValue::UserData(lua.create_userdata(EnumItemUd {
                    enum_name,
                    item_name,
                })?)
            } else {
                LuaValue::String(lua.create_string(s)?)
            }
        }
        RbxValue::Vector2(v) => LuaValue::UserData(lua.create_userdata(Vector2Ud(*v))?),
        RbxValue::Vector3(v) => LuaValue::UserData(lua.create_userdata(Vector3Ud(*v))?),
        RbxValue::Color3(v) => LuaValue::UserData(lua.create_userdata(Color3Ud(*v))?),
        RbxValue::Instance(id) => {
            let alive = state.scene.borrow().get(*id).is_some();
            if alive {
                LuaValue::UserData(create_instance_ud(lua, state, *id)?)
            } else {
                LuaValue::Nil
            }
        }
        RbxValue::Array(items) => {
            let table = lua.create_table()?;
            for (i, item) in items.iter().enumerate() {
                table.raw_set(i + 1, rbx_to_lua(lua, state, item)?)?;
            }
            LuaValue::Table(table)
        }
        RbxValue::Map(map) => {
            if let Some(cf) = map_as_cframe(map) {
                return Ok(LuaValue::UserData(lua.create_userdata(CFrameUd { pos: cf })?));
            }
            if let Some((x, y)) = map_as_udim2(map) {
                return Ok(LuaValue::UserData(lua.create_userdata(UDim2Ud {
                    x: UDimUd {
                        scale: x.0,
                        offset: x.1,
                    },
                    y: UDimUd {
                        scale: y.0,
                        offset: y.1,
                    },
                })?));
            }
            if let Some((scale, offset)) = map_as_udim(map) {
                return Ok(LuaValue::UserData(lua.create_userdata(UDimUd {
                    scale,
                    offset,
                })?));
            }
            let table = lua.create_table()?;
            for (k, v) in map {
                table.raw_set(k.as_str(), rbx_to_lua(lua, state, v)?)?;
            }
            LuaValue::Table(table)
        }
    })
}

/// Convert a Lua value (e.g. a property assignment) into a `rbx_core::Value`.
pub fn lua_to_rbx(lua: &Lua, state: &StateRef, value: &LuaValue) -> mlua::Result<RbxValue> {
    Ok(match value {
        LuaValue::Nil => RbxValue::Nil,
        LuaValue::Boolean(b) => RbxValue::Bool(*b),
        LuaValue::Integer(i) => RbxValue::Number(*i as f64),
        LuaValue::Number(n) => RbxValue::Number(*n),
        LuaValue::String(s) => RbxValue::String(s.to_string_lossy()),
        LuaValue::Table(t) => table_to_rbx(lua, state, t)?,
        LuaValue::UserData(ud) => {
            if let Ok(x) = ud.borrow::<InstanceUd>() {
                RbxValue::Instance(x.id)
            } else if let Ok(x) = ud.borrow::<Vector3Ud>() {
                RbxValue::Vector3(x.0)
            } else if let Ok(x) = ud.borrow::<Vector2Ud>() {
                RbxValue::Vector2(x.0)
            } else if let Ok(x) = ud.borrow::<Color3Ud>() {
                RbxValue::Color3(x.0)
            } else if let Ok(x) = ud.borrow::<BrickColorUd>() {
                RbxValue::Color3(x.color)
            } else if let Ok(x) = ud.borrow::<CFrameUd>() {
                cframe_to_rbx(x.pos)
            } else if let Ok(x) = ud.borrow::<UDim2Ud>() {
                let mut m = BTreeMap::new();
                m.insert("XScale".to_string(), RbxValue::Number(x.x.scale as f64));
                m.insert("XOffset".to_string(), RbxValue::Number(x.x.offset as f64));
                m.insert("YScale".to_string(), RbxValue::Number(x.y.scale as f64));
                m.insert("YOffset".to_string(), RbxValue::Number(x.y.offset as f64));
                RbxValue::Map(m)
            } else if let Ok(x) = ud.borrow::<UDimUd>() {
                let mut m = BTreeMap::new();
                m.insert("Scale".to_string(), RbxValue::Number(x.scale as f64));
                m.insert("Offset".to_string(), RbxValue::Number(x.offset as f64));
                RbxValue::Map(m)
            } else if let Ok(x) = ud.borrow::<EnumItemUd>() {
                RbxValue::String(format!("Enum.{}.{}", x.enum_name, x.item_name))
            } else {
                return Err(mlua::Error::RuntimeError(
                    "cannot convert Lua userdata to a Roblox value".into(),
                ));
            }
        }
        other => {
            return Err(mlua::Error::RuntimeError(format!(
                "cannot convert Lua {} to a Roblox value",
                other.type_name()
            )))
        }
    })
}

fn rbx_number(v: &RbxValue) -> Option<f64> {
    match v {
        RbxValue::Number(n) => Some(*n),
        _ => None,
    }
}

fn cframe_to_rbx(pos: [f32; 3]) -> RbxValue {
    let mut m = BTreeMap::new();
    for (i, k) in ["X", "Y", "Z"].iter().enumerate() {
        m.insert(k.to_string(), RbxValue::Number(pos[i] as f64));
    }
    let identity = [
        ("R00", 1.0),
        ("R01", 0.0),
        ("R02", 0.0),
        ("R10", 0.0),
        ("R11", 1.0),
        ("R12", 0.0),
        ("R20", 0.0),
        ("R21", 0.0),
        ("R22", 1.0),
    ];
    for (k, v) in identity {
        m.insert(k.to_string(), RbxValue::Number(v));
    }
    RbxValue::Map(m)
}

fn map_as_cframe(map: &BTreeMap<String, RbxValue>) -> Option<[f32; 3]> {
    let get = |k: &str| map.get(k).and_then(rbx_number);
    if !map.contains_key("R00") {
        return None;
    }
    Some([
        get("X")? as f32,
        get("Y")? as f32,
        get("Z")? as f32,
    ])
}

fn map_as_udim2(map: &BTreeMap<String, RbxValue>) -> Option<((f32, f32), (f32, f32))> {
    let get = |k: &str| map.get(k).and_then(rbx_number);
    if !(map.contains_key("XScale")
        && map.contains_key("YScale")
        && map.contains_key("XOffset")
        && map.contains_key("YOffset"))
    {
        return None;
    }
    Some((
        (get("XScale")? as f32, get("XOffset")? as f32),
        (get("YScale")? as f32, get("YOffset")? as f32),
    ))
}

fn map_as_udim(map: &BTreeMap<String, RbxValue>) -> Option<(f32, f32)> {
    if map.len() != 2 || !map.contains_key("Scale") || !map.contains_key("Offset") {
        return None;
    }
    let get = |k: &str| map.get(k).and_then(rbx_number);
    Some((get("Scale")? as f32, get("Offset")? as f32))
}

fn table_to_rbx(lua: &Lua, state: &StateRef, table: &mlua::Table) -> mlua::Result<RbxValue> {
    let mut pairs = Vec::new();
    for pair in table.pairs::<LuaValue, LuaValue>() {
        let (k, v) = pair?;
        pairs.push((k, v));
    }
    let n = pairs.len();
    let mut is_sequence = n > 0;
    if is_sequence {
        let mut seen = vec![false; n];
        for (k, _) in &pairs {
            match k {
                LuaValue::Integer(i) if *i >= 1 && (*i as usize) <= n => {
                    let idx = (*i as usize) - 1;
                    if seen[idx] {
                        is_sequence = false;
                        break;
                    }
                    seen[idx] = true;
                }
                _ => {
                    is_sequence = false;
                    break;
                }
            }
        }
        if is_sequence && !seen.iter().all(|s| *s) {
            is_sequence = false;
        }
    }
    if n == 0 || is_sequence {
        let mut items = Vec::with_capacity(n);
        for i in 1..=n {
            let v: LuaValue = table.raw_get(i)?;
            items.push(lua_to_rbx(lua, state, &v)?);
        }
        Ok(RbxValue::Array(items))
    } else {
        let mut map = BTreeMap::new();
        for (k, v) in pairs {
            let key = lua_tostring(lua, &k);
            map.insert(key, lua_to_rbx(lua, state, &v)?);
        }
        Ok(RbxValue::Map(map))
    }
}

/// Convert any Lua value into the public `ScriptValue` tree.
pub fn lua_to_script_value(lua: &Lua, state: &StateRef, value: &LuaValue) -> ScriptValue {
    match value {
        LuaValue::Nil => ScriptValue::Nil,
        LuaValue::Boolean(b) => ScriptValue::Bool(*b),
        LuaValue::Integer(i) => ScriptValue::Number(*i as f64),
        LuaValue::Number(n) => ScriptValue::Number(*n),
        LuaValue::String(s) => ScriptValue::String(s.to_string_lossy()),
        LuaValue::Table(t) => script_value_from_table(lua, state, t),
        LuaValue::UserData(ud) => {
            if let Ok(x) = ud.borrow::<InstanceUd>() {
                ScriptValue::Instance(x.id)
            } else if let Ok(x) = ud.borrow::<Vector3Ud>() {
                ScriptValue::Vector3(x.0)
            } else if let Ok(x) = ud.borrow::<Vector2Ud>() {
                ScriptValue::Vector2(x.0)
            } else if let Ok(x) = ud.borrow::<Color3Ud>() {
                ScriptValue::Color3(x.0)
            } else if let Ok(x) = ud.borrow::<EnumItemUd>() {
                ScriptValue::Other(format!("Enum.{}.{}", x.enum_name, x.item_name))
            } else {
                ScriptValue::Other(lua_tostring(lua, value))
            }
        }
        other => ScriptValue::Other(lua_tostring(lua, other)),
    }
}

fn script_value_from_table(lua: &Lua, state: &StateRef, table: &mlua::Table) -> ScriptValue {
    // Gather all pairs once; pure array tables (dense 1..n) become `Array`.
    let mut pairs: Vec<(LuaValue, LuaValue)> = Vec::new();
    for pair in table.pairs::<LuaValue, LuaValue>() {
        match pair {
            Ok(kv) => pairs.push(kv),
            Err(_) => break,
        }
    }
    if pairs.is_empty() {
        return ScriptValue::Array(Vec::new());
    }
    let n = pairs.len();
    let mut lookup: Vec<Option<LuaValue>> = vec![None; n];
    let mut is_sequence = true;
    for (k, v) in &pairs {
        match k {
            LuaValue::Integer(i) if *i >= 1 && (*i as usize) <= n => {
                let idx = (*i as usize) - 1;
                if lookup[idx].is_some() {
                    is_sequence = false;
                    break;
                }
                lookup[idx] = Some(v.clone());
            }
            _ => {
                is_sequence = false;
                break;
            }
        }
    }
    if is_sequence {
        if let Some(items) = lookup.into_iter().collect::<Option<Vec<_>>>() {
            return ScriptValue::Array(
                items
                    .iter()
                    .map(|v| lua_to_script_value(lua, state, v))
                    .collect(),
            );
        }
    }
    let mut map = BTreeMap::new();
    for (k, v) in &pairs {
        map.insert(
            lua_tostring(lua, k),
            lua_to_script_value(lua, state, v),
        );
    }
    ScriptValue::Map(map)
}

/// Extract a number from a Lua value (accepts integer and float subtypes).
pub fn value_as_f64(v: &LuaValue) -> Option<f64> {
    match v {
        LuaValue::Integer(i) => Some(*i as f64),
        LuaValue::Number(n) => Some(*n),
        _ => None,
    }
}
