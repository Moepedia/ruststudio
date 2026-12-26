//! Roblox instance userdata: `Instance`, `game`, `.Changed` events and connections.

use std::collections::BTreeMap;
use std::rc::Rc;

use mlua::{
    AnyUserData, Function, Lua, MetaMethod, Table, UserData, UserDataMethods, Value as LuaValue,
};
use rbx_core::{InstanceId, Scene, Value as RbxValue};

use crate::state::{
    create_connection_ud, create_event_ud, create_instance_ud, lua_to_rbx, rbx_to_lua, StateRef,
};

fn rt(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

#[derive(Clone)]
pub struct InstanceUd {
    pub state: StateRef,
    pub id: InstanceId,
}

#[derive(Clone)]
pub struct GameUd {
    pub state: StateRef,
}

#[derive(Clone)]
pub struct EventUd {
    pub state: StateRef,
    pub id: InstanceId,
}

#[derive(Clone)]
pub struct ConnectionUd {
    pub state: StateRef,
    pub cid: u64,
}

// ---------------------------------------------------------------------------------------------
// Class hierarchy (approximate Roblox inheritance)
// ---------------------------------------------------------------------------------------------

fn class_ancestors(class: &str) -> &'static [&'static str] {
    match class {
        "Workspace" => &["Model", "PVInstance"],
        "Model" => &["PVInstance"],
        "Part" => &["FormFactorPart", "BasePart", "PVInstance"],
        "SpawnLocation" | "Seat" => &["Part", "FormFactorPart", "BasePart", "PVInstance"],
        "WedgePart" => &["FormFactorPart", "BasePart", "PVInstance"],
        "CornerWedgePart" | "MeshPart" | "TrussPart" | "UnionOperation" | "NegateOperation" => {
            &["BasePart", "PVInstance"]
        }
        "BasePart" | "FormFactorPart" => &["PVInstance"],
        "Script" => &["BaseScript", "LuaSourceContainer"],
        "LocalScript" => &["Script", "BaseScript", "LuaSourceContainer"],
        "ModuleScript" => &["LuaSourceContainer"],
        "Frame" | "TextLabel" | "TextButton" | "TextBox" | "ImageLabel" | "ImageButton"
        | "ScrollingFrame" | "ViewportFrame" => &["GuiObject", "GuiBase2d", "GuiBase"],
        "ScreenGui" | "SurfaceGui" | "BillboardGui" => {
            &["LayerCollector", "GuiBase2d", "GuiBase"]
        }
        "PointLight" | "SpotLight" | "SurfaceLight" => &["Light"],
        "Decal" | "Texture" => &["FaceInstance"],
        "Camera" => &["PVInstance"],
        _ => &[],
    }
}

/// Approximate `Instance:IsA(class)` check (everything is an `Instance`).
pub fn class_is_a(class: &str, target: &str) -> bool {
    if class == target || target == "Instance" {
        return true;
    }
    class_ancestors(class).contains(&target)
}

// ---------------------------------------------------------------------------------------------
// Scene navigation helpers (never call Lua while a Scene borrow is held)
// ---------------------------------------------------------------------------------------------

fn find_child_recursive(scene: &Scene, parent: InstanceId, name: &str) -> Option<InstanceId> {
    if let Some(found) = scene.find_child(parent, name) {
        return Some(found);
    }
    let children = scene.get(parent)?.children.clone();
    for child in children {
        if let Some(found) = find_child_recursive(scene, child, name) {
            return Some(found);
        }
    }
    None
}

fn find_first_which_is_a(
    scene: &Scene,
    parent: InstanceId,
    target: &str,
    recursive: bool,
) -> Option<InstanceId> {
    let children = scene.get(parent)?.children.clone();
    for child in &children {
        if let Some(inst) = scene.get(*child) {
            if class_is_a(&inst.class_name, target) {
                return Some(*child);
            }
        }
    }
    if recursive {
        for child in children {
            if let Some(found) = find_first_which_is_a(scene, child, target, true) {
                return Some(found);
            }
        }
    }
    None
}

fn children_table(lua: &Lua, state: &StateRef, ids: Vec<InstanceId>) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    for (i, id) in ids.into_iter().enumerate() {
        table.raw_set(i + 1, create_instance_ud(lua, state, id)?)?;
    }
    Ok(table)
}

fn assign_name(
    lua: &Lua,
    state: &StateRef,
    id: InstanceId,
    value: &LuaValue,
) -> mlua::Result<()> {
    let s = match value {
        LuaValue::String(s) => s.to_string_lossy(),
        _ => return Err(rt("Unable to assign property Name. string expected")),
    };
    let ok = {
        let mut scene = state.scene.borrow_mut();
        let exists = scene.get(id).is_some();
        if exists {
            // Keep the structural `name` field and the "Name" property in sync regardless of
            // how the core implements `set_property` for "Name".
            if let Some(inst) = scene.get_mut(id) {
                inst.name = s.clone();
            }
            let _ = scene.set_property(id, "Name", RbxValue::String(s));
            scene.version += 1;
        }
        exists
    };
    if !ok {
        return Err(rt("Unable to assign property Name. Instance was destroyed"));
    }
    state.fire_changed(lua, id, "Name");
    Ok(())
}

fn assign_parent(
    lua: &Lua,
    state: &StateRef,
    id: InstanceId,
    value: &LuaValue,
) -> mlua::Result<()> {
    let new_parent = match value {
        LuaValue::Nil => None,
        LuaValue::UserData(ud) => {
            let p = ud
                .borrow::<InstanceUd>()
                .map_err(|_| rt("Unable to assign property Parent. Instance expected"))?;
            let pid = p.id;
            drop(p);
            if state.scene.borrow().get(pid).is_none() {
                return Err(rt(
                    "Unable to assign property Parent. Parent instance does not exist",
                ));
            }
            Some(pid)
        }
        _ => return Err(rt("Unable to assign property Parent. Instance expected")),
    };
    let ok = state.scene.borrow_mut().set_parent(id, new_parent);
    if !ok {
        return Err(rt(
            "Unable to assign property Parent. Failed to set parent (would create a cycle or instance was destroyed)",
        ));
    }
    state.fire_changed(lua, id, "Parent");
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Clone support
// ---------------------------------------------------------------------------------------------

struct Snapshot {
    class_name: String,
    name: String,
    enabled: bool,
    properties: BTreeMap<String, RbxValue>,
    children: Vec<Snapshot>,
}

fn snapshot(scene: &Scene, id: InstanceId) -> Option<Snapshot> {
    let inst = scene.get(id)?;
    let mut children = Vec::new();
    for child in &inst.children {
        children.push(snapshot(scene, *child)?);
    }
    Some(Snapshot {
        class_name: inst.class_name.clone(),
        name: inst.name.clone(),
        enabled: inst.enabled,
        properties: inst.properties.clone(),
        children,
    })
}

fn clone_into_scene(scene: &mut Scene, snap: &Snapshot, parent: Option<InstanceId>) -> InstanceId {
    let id = scene.create(&snap.class_name, &snap.name, parent);
    if let Some(inst) = scene.get_mut(id) {
        inst.enabled = snap.enabled;
    }
    for (k, v) in &snap.properties {
        if k == "Name" {
            continue;
        }
        scene.set_property(id, k, v.clone());
    }
    for child in &snap.children {
        clone_into_scene(scene, child, Some(id));
    }
    id
}

// ---------------------------------------------------------------------------------------------
// Instance userdata
// ---------------------------------------------------------------------------------------------

impl UserData for InstanceUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method(
            "FindFirstChild",
            |lua, this: &Self, (name, recursive): (String, Option<bool>)| {
                let found = {
                    let scene = this.state.scene.borrow();
                    if scene.get(this.id).is_none() {
                        None
                    } else if recursive.unwrap_or(false) {
                        find_child_recursive(&scene, this.id, &name)
                    } else {
                        scene.find_child(this.id, &name)
                    }
                };
                match found {
                    Some(cid) => Ok(LuaValue::UserData(create_instance_ud(
                        lua,
                        &this.state,
                        cid,
                    )?)),
                    None => Ok(LuaValue::Nil),
                }
            },
        );

        methods.add_method("FindFirstChildOfClass", |lua, this: &Self, class_name: String| {
            let found = {
                let scene = this.state.scene.borrow();
                if scene.get(this.id).is_none() {
                    None
                } else {
                    scene.find_first_child_of_class(this.id, &class_name)
                }
            };
            match found {
                Some(cid) => Ok(LuaValue::UserData(create_instance_ud(
                    lua,
                    &this.state,
                    cid,
                )?)),
                None => Ok(LuaValue::Nil),
            }
        });

        methods.add_method(
            "FindFirstChildWhichIsA",
            |lua, this: &Self, (class_name, recursive): (String, Option<bool>)| {
                let found = {
                    let scene = this.state.scene.borrow();
                    if scene.get(this.id).is_none() {
                        None
                    } else {
                        find_first_which_is_a(
                            &scene,
                            this.id,
                            &class_name,
                            recursive.unwrap_or(false),
                        )
                    }
                };
                match found {
                    Some(cid) => Ok(LuaValue::UserData(create_instance_ud(
                        lua,
                        &this.state,
                        cid,
                    )?)),
                    None => Ok(LuaValue::Nil),
                }
            },
        );

        methods.add_method(
            "WaitForChild",
            |lua, this: &Self, (name, _timeout): (String, Option<f64>)| {
                let found = {
                    let scene = this.state.scene.borrow();
                    scene.find_child(this.id, &name)
                };
                match found {
                    Some(cid) => Ok(LuaValue::UserData(create_instance_ud(
                        lua,
                        &this.state,
                        cid,
                    )?)),
                    None => {
                        let full = {
                            let scene = this.state.scene.borrow();
                            scene.full_name(this.id)
                        };
                        Err(rt(format!(
                            "Infinite yield possible on '{full}:WaitForChild(\"{name}\")'"
                        )))
                    }
                }
            },
        );

        methods.add_method("GetChildren", |lua, this: &Self, ()| {
            let ids = {
                let scene = this.state.scene.borrow();
                scene
                    .get(this.id)
                    .map(|i| i.children.clone())
                    .unwrap_or_default()
            };
            Ok(LuaValue::Table(children_table(lua, &this.state, ids)?))
        });

        methods.add_method("GetDescendants", |lua, this: &Self, ()| {
            let ids = {
                let scene = this.state.scene.borrow();
                scene.descendants(this.id)
            };
            Ok(LuaValue::Table(children_table(lua, &this.state, ids)?))
        });

        methods.add_method("GetFullName", |_lua, this: &Self, ()| {
            let scene = this.state.scene.borrow();
            Ok(scene.full_name(this.id))
        });

        methods.add_method("IsA", |_lua, this: &Self, class_name: String| {
            let scene = this.state.scene.borrow();
            let is_a = scene
                .get(this.id)
                .map(|i| class_is_a(&i.class_name, &class_name))
                .unwrap_or(false);
            Ok(is_a)
        });

        methods.add_method("Destroy", |lua, this: &Self, ()| {
            let ids: Vec<InstanceId> = {
                let scene = this.state.scene.borrow();
                let mut ids = vec![this.id];
                ids.extend(scene.descendants(this.id));
                ids
            };
            {
                let mut scene = this.state.scene.borrow_mut();
                scene.remove(this.id);
                // Defensive: if a core implementation only removes the node itself, remove any
                // descendants that survived.
                for d in ids.iter().skip(1) {
                    if scene.get(*d).is_some() {
                        scene.remove(*d);
                    }
                }
            }
            this.state.cleanup_events(lua, &ids);
            {
                let mut attrs = this.state.attributes.borrow_mut();
                attrs.retain(|(iid, _), _| !ids.contains(iid));
            }
            Ok(())
        });

        methods.add_method("Clone", |lua, this: &Self, ()| {
            let snap = {
                let scene = this.state.scene.borrow();
                snapshot(&scene, this.id)
            };
            let Some(snap) = snap else {
                return Err(rt("Cannot clone a destroyed instance"));
            };
            let new_id = {
                let mut scene = this.state.scene.borrow_mut();
                clone_into_scene(&mut scene, &snap, None)
            };
            Ok(lua.create_userdata(InstanceUd {
                state: this.state.clone(),
                id: new_id,
            })?)
        });

        methods.add_method("ClearAllChildren", |lua, this: &Self, ()| {
            let child_ids = {
                let scene = this.state.scene.borrow();
                scene
                    .get(this.id)
                    .map(|i| i.children.clone())
                    .unwrap_or_default()
            };
            let mut all = Vec::new();
            {
                let scene = this.state.scene.borrow();
                for c in &child_ids {
                    all.push(*c);
                    all.extend(scene.descendants(*c));
                }
            }
            {
                let mut scene = this.state.scene.borrow_mut();
                for c in &child_ids {
                    scene.remove(*c);
                }
                for d in &all {
                    if scene.get(*d).is_some() {
                        scene.remove(*d);
                    }
                }
            }
            this.state.cleanup_events(lua, &all);
            Ok(())
        });

        methods.add_method("GetAttribute", |lua, this: &Self, name: String| {
            let value = this
                .state
                .attributes
                .borrow()
                .get(&(this.id, name))
                .cloned();
            match value {
                Some(v) => rbx_to_lua(lua, &this.state, &v),
                None => Ok(LuaValue::Nil),
            }
        });

        methods.add_method("SetAttribute", |lua, this: &Self, (name, value): (String, LuaValue)| {
            let converted = lua_to_rbx(lua, &this.state, &value)?;
            let mut attrs = this.state.attributes.borrow_mut();
            if matches!(converted, RbxValue::Nil) {
                attrs.remove(&(this.id, name));
            } else {
                attrs.insert((this.id, name), converted);
            }
            Ok(())
        });

        methods.add_method("SetParent", |lua, this: &Self, parent: LuaValue| {
            assign_parent(lua, &this.state, this.id, &parent)
        });

        // Dynamic property access fallback (methods are resolved before this).
        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            let state = &this.state;
            let id = this.id;
            match key.as_str() {
                "Name" => {
                    let scene = state.scene.borrow();
                    return match scene.get(id) {
                        Some(inst) => Ok(LuaValue::String(lua.create_string(&inst.name)?)),
                        None => Ok(LuaValue::Nil),
                    };
                }
                "ClassName" => {
                    let scene = state.scene.borrow();
                    return match scene.get(id) {
                        Some(inst) => Ok(LuaValue::String(lua.create_string(&inst.class_name)?)),
                        None => Ok(LuaValue::Nil),
                    };
                }
                "Parent" => {
                    let parent = {
                        let scene = state.scene.borrow();
                        scene.get(id).and_then(|inst| inst.parent)
                    };
                    return match parent {
                        Some(pid) => Ok(LuaValue::UserData(create_instance_ud(lua, state, pid)?)),
                        None => Ok(LuaValue::Nil),
                    };
                }
                "Changed" => {
                    let event = create_event_ud(lua, state, id)?;
                    return Ok(LuaValue::UserData(event));
                }
                _ => {}
            }
            // Stored property from the Scene.
            let prop = {
                let scene = state.scene.borrow();
                scene.get_property(id, &key).cloned()
            };
            if let Some(value) = prop {
                return rbx_to_lua(lua, state, &value);
            }
            // Child lookup by name (Roblox-style indexing, e.g. workspace.Part).
            let child = {
                let scene = state.scene.borrow();
                scene.find_child(id, &key)
            };
            if let Some(cid) = child {
                return Ok(LuaValue::UserData(create_instance_ud(lua, state, cid)?));
            }
            Ok(LuaValue::Nil)
        });

        methods.add_meta_method_mut(
            MetaMethod::NewIndex,
            |lua, this: &mut Self, (key, value): (String, LuaValue)| {
                let state = &this.state;
                let id = this.id;
                match key.as_str() {
                    "ClassName" => Err(rt(
                        "Unable to assign property ClassName. Property is read-only",
                    )),
                    "Name" => assign_name(lua, state, id, &value),
                    "Parent" => assign_parent(lua, state, id, &value),
                    _ => {
                        let converted = lua_to_rbx(lua, state, &value)?;
                        let ok = {
                            let mut scene = state.scene.borrow_mut();
                            let exists = scene.get(id).is_some();
                            if exists {
                                scene.set_property(id, &key, converted)
                            } else {
                                false
                            }
                        };
                        if !ok {
                            return Err(rt(format!(
                                "Unable to assign property {key}. Instance does not exist"
                            )));
                        }
                        state.fire_changed(lua, id, &key);
                        Ok(())
                    }
                }
            },
        );

        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            let get = |v: &LuaValue| match v {
                LuaValue::UserData(ud) => ud
                    .borrow::<InstanceUd>()
                    .ok()
                    .map(|i| (i.state.clone(), i.id)),
                _ => None,
            };
            Ok(match (get(&a), get(&b)) {
                (Some((sa, ia)), Some((sb, ib))) => Rc::ptr_eq(&sa, &sb) && ia == ib,
                _ => false,
            })
        });

        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            let scene = this.state.scene.borrow();
            Ok(match scene.get(this.id) {
                Some(inst) => inst.name.clone(),
                None => "Instance".to_string(),
            })
        });
    }
}

// ---------------------------------------------------------------------------------------------
// game (DataModel)
// ---------------------------------------------------------------------------------------------

impl UserData for GameUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("GetService", |lua, this: &Self, name: String| {
            let id = this.state.ensure_service(&name);
            Ok(lua.create_userdata(InstanceUd {
                state: this.state.clone(),
                id,
            })?)
        });

        methods.add_method(
            "FindFirstChild",
            |lua, this: &Self, (name, recursive): (String, Option<bool>)| {
                let root = this.state.scene.borrow().root;
                let found = {
                    let scene = this.state.scene.borrow();
                    if recursive.unwrap_or(false) {
                        find_child_recursive(&scene, root, &name)
                    } else {
                        scene.find_child(root, &name)
                    }
                };
                match found {
                    Some(cid) => Ok(LuaValue::UserData(create_instance_ud(
                        lua,
                        &this.state,
                        cid,
                    )?)),
                    None => Ok(LuaValue::Nil),
                }
            },
        );

        methods.add_method("FindFirstChildOfClass", |lua, this: &Self, class_name: String| {
            let root = this.state.scene.borrow().root;
            let found = {
                let scene = this.state.scene.borrow();
                scene.find_first_child_of_class(root, &class_name)
            };
            match found {
                Some(cid) => Ok(LuaValue::UserData(create_instance_ud(
                    lua,
                    &this.state,
                    cid,
                )?)),
                None => Ok(LuaValue::Nil),
            }
        });

        methods.add_method("GetChildren", |lua, this: &Self, ()| {
            let ids = {
                let scene = this.state.scene.borrow();
                scene
                    .get(scene.root)
                    .map(|i| i.children.clone())
                    .unwrap_or_default()
            };
            Ok(LuaValue::Table(children_table(lua, &this.state, ids)?))
        });

        methods.add_method("GetDescendants", |lua, this: &Self, ()| {
            let ids = {
                let scene = this.state.scene.borrow();
                scene.descendants(scene.root)
            };
            Ok(LuaValue::Table(children_table(lua, &this.state, ids)?))
        });

        methods.add_method("GetFullName", |_lua, _this: &Self, ()| Ok("game".to_string()));

        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            match key.as_str() {
                "Workspace" => {
                    let id = this.state.ensure_workspace();
                    Ok(LuaValue::UserData(create_instance_ud(lua, &this.state, id)?))
                }
                _ => Ok(LuaValue::Nil),
            }
        });

        methods.add_meta_method(MetaMethod::ToString, |_lua, _this: &Self, ()| {
            Ok("game".to_string())
        });
    }
}

// ---------------------------------------------------------------------------------------------
// .Changed event & connection
// ---------------------------------------------------------------------------------------------

impl UserData for EventUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Connect", |lua, this: &Self, func: Function| {
            let key = lua.create_registry_value(func)?;
            let cid = this.state.add_connection(this.id, "Changed", key, false);
            Ok(LuaValue::UserData(create_connection_ud(
                lua,
                &this.state,
                cid,
            )?))
        });
        methods.add_method("Once", |lua, this: &Self, func: Function| {
            let key = lua.create_registry_value(func)?;
            let cid = this.state.add_connection(this.id, "Changed", key, true);
            Ok(LuaValue::UserData(create_connection_ud(
                lua,
                &this.state,
                cid,
            )?))
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, _this: &Self, ()| {
            Ok("Changed".to_string())
        });
    }
}

impl UserData for ConnectionUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Disconnect", |lua, this: &Self, ()| {
            this.state.disconnect(lua, this.cid);
            Ok(())
        });
        methods.add_meta_method(MetaMethod::Index, |_lua, this: &Self, key: String| {
            match key.as_str() {
                "Connected" => Ok(LuaValue::Boolean(this.state.is_connected(this.cid))),
                _ => Ok(LuaValue::Nil),
            }
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Instance global table
// ---------------------------------------------------------------------------------------------

pub fn create_instance_table(lua: &Lua, state: &StateRef) -> mlua::Result<Table> {
    let table = lua.create_table()?;

    let state_new = state.clone();
    table.set(
        "new",
        lua.create_function(move |lua, (class_name, parent): (String, Option<LuaValue>)| {
            if class_name.trim().is_empty() {
                return Err(rt("Instance.new expects a non-empty className"));
            }
            let parent_id = match parent {
                None | Some(LuaValue::Nil) => None,
                Some(LuaValue::UserData(ud)) => {
                    let p = ud
                        .borrow::<InstanceUd>()
                        .map_err(|_| rt("Instance.new parent must be an Instance or nil"))?;
                    let pid = p.id;
                    drop(p);
                    if state_new.scene.borrow().get(pid).is_none() {
                        return Err(rt("Instance.new parent instance does not exist"));
                    }
                    Some(pid)
                }
                Some(_) => return Err(rt("Instance.new parent must be an Instance or nil")),
            };
            let id = {
                let mut scene = state_new.scene.borrow_mut();
                scene.create(&class_name, &class_name, parent_id)
            };
            Ok(lua.create_userdata(InstanceUd {
                state: state_new.clone(),
                id,
            })?)
        })?,
    )?;

    let state_existing = state.clone();
    table.set(
        "fromExisting",
        lua.create_function(move |lua, id: u64| {
            if state_existing.scene.borrow().get(id).is_none() {
                return Err(rt(format!("Instance.fromExisting: no instance with id {id}")));
            }
            Ok(lua.create_userdata(InstanceUd {
                state: state_existing.clone(),
                id,
            })?)
        })?,
    )?;

    Ok(table)
}

/// Create a `game` userdata for the scene root.
pub fn create_game_ud(lua: &Lua, state: &StateRef) -> mlua::Result<AnyUserData> {
    lua.create_userdata(GameUd {
        state: state.clone(),
    })
}
