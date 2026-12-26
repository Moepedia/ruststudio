//! Roblox services: RunService, Players, UserInputService, etc.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{
    AnyUserData, Function, Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods,
    Value as LuaValue,
};
use rbx_core::InstanceId;

use crate::instance::{ConnectionUd, EventUd, InstanceUd};
use crate::state::{get_state, StateRef};

fn rt(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

// ============================================================================
// RunService: frame event scheduler
// ============================================================================

/// Per-frame event queue (Heartbeat, Stepped, RenderStepped)
pub struct FrameScheduler {
    heartbeat: Vec<(u64, mlua::RegistryKey)>,
    stepped: Vec<(u64, mlua::RegistryKey)>,
    render_stepped: Vec<(u64, mlua::RegistryKey)>,
    next_binding_id: u64,
}

impl FrameScheduler {
    pub fn new() -> Self {
        FrameScheduler {
            heartbeat: Vec::new(),
            stepped: Vec::new(),
            render_stepped: Vec::new(),
            next_binding_id: 1,
        }
    }

    pub fn bind_heartbeat(&mut self, key: mlua::RegistryKey) -> u64 {
        let id = self.next_binding_id;
        self.next_binding_id += 1;
        self.heartbeat.push((id, key));
        id
    }

    pub fn bind_stepped(&mut self, key: mlua::RegistryKey) -> u64 {
        let id = self.next_binding_id;
        self.next_binding_id += 1;
        self.stepped.push((id, key));
        id
    }

    pub fn bind_render_stepped(&mut self, key: mlua::RegistryKey) -> u64 {
        let id = self.next_binding_id;
        self.next_binding_id += 1;
        self.render_stepped.push((id, key));
        id
    }

    pub fn unbind(&mut self, id: u64) {
        self.heartbeat.retain(|(bid, _)| *bid != id);
        self.stepped.retain(|(bid, _)| *bid != id);
        self.render_stepped.retain(|(bid, _)| *bid != id);
    }

    pub fn fire_heartbeat(&mut self, lua: &Lua) -> mlua::Result<()> {
        let mut errors = Vec::new();
        for (_, key) in &self.heartbeat {
            if let Ok(func) = lua.registry_value::<Function>(key) {
                if let Err(e) = func.call::<()>(()) {
                    errors.push(format!("{e}"));
                }
            }
        }
        if !errors.is_empty() {
            for err in errors {
                get_state(lua).log(format!("[Heartbeat error] {err}"));
            }
        }
        Ok(())
    }

    pub fn fire_stepped(&mut self, lua: &Lua) -> mlua::Result<()> {
        let mut errors = Vec::new();
        for (_, key) in &self.stepped {
            if let Ok(func) = lua.registry_value::<Function>(key) {
                if let Err(e) = func.call::<()>(()) {
                    errors.push(format!("{e}"));
                }
            }
        }
        if !errors.is_empty() {
            for err in errors {
                get_state(lua).log(format!("[Stepped error] {err}"));
            }
        }
        Ok(())
    }

    pub fn fire_render_stepped(&mut self, lua: &Lua) -> mlua::Result<()> {
        let mut errors = Vec::new();
        for (_, key) in &self.render_stepped {
            if let Ok(func) = lua.registry_value::<Function>(key) {
                if let Err(e) = func.call::<()>(()) {
                    errors.push(format!("{e}"));
                }
            }
        }
        if !errors.is_empty() {
            for err in errors {
                get_state(lua).log(format!("[RenderStepped error] {err}"));
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct RunServiceUd {
    pub state: StateRef,
}

#[derive(Clone)]
pub struct BindingUd {
    pub state: StateRef,
    pub binding_id: u64,
    pub event_name: String,
}

impl UserData for RunServiceUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("BindToHeartbeat", |lua, this: &Self, func: Function| {
            let key = lua.create_registry_value(func)?;
            let binding_id = {
                let mut scheduler = this.state.frame_scheduler.borrow_mut();
                scheduler.bind_heartbeat(key)
            };
            Ok(lua.create_userdata(BindingUd {
                state: this.state.clone(),
                binding_id,
                event_name: "Heartbeat".to_string(),
            })?)
        });

        methods.add_method("BindToStepped", |lua, this: &Self, func: Function| {
            let key = lua.create_registry_value(func)?;
            let binding_id = {
                let mut scheduler = this.state.frame_scheduler.borrow_mut();
                scheduler.bind_stepped(key)
            };
            Ok(lua.create_userdata(BindingUd {
                state: this.state.clone(),
                binding_id,
                event_name: "Stepped".to_string(),
            })?)
        });

        methods.add_method("BindToRenderStepped", |lua, this: &Self, func: Function| {
            let key = lua.create_registry_value(func)?;
            let binding_id = {
                let mut scheduler = this.state.frame_scheduler.borrow_mut();
                scheduler.bind_render_stepped(key)
            };
            Ok(lua.create_userdata(BindingUd {
                state: this.state.clone(),
                binding_id,
                event_name: "RenderStepped".to_string(),
            })?)
        });

        methods.add_method("IsRunning", |_lua, _this: &Self, ()| Ok(true));
    }
}

impl UserData for BindingUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Disconnect", |_lua, this: &Self, ()| {
            let mut scheduler = this.state.frame_scheduler.borrow_mut();
            scheduler.unbind(this.binding_id);
            Ok(())
        });
    }
}

// ============================================================================
// Players service
// ============================================================================

#[derive(Clone)]
pub struct PlayersServiceUd {
    pub state: StateRef,
}

#[derive(Clone)]
pub struct PlayerUd {
    pub state: StateRef,
    pub id: InstanceId,
}

impl UserData for PlayersServiceUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("GetPlayers", |lua, this: &Self, ()| {
            let scene = this.state.scene.borrow();
            let player_ids = scene
                .descendants(scene.root)
                .into_iter()
                .filter(|id| {
                    scene
                        .get(*id)
                        .map(|i| i.class_name == "Player")
                        .unwrap_or(false)
                })
                .collect::<Vec<_>>();
            drop(scene);

            let table = lua.create_table()?;
            for (i, id) in player_ids.into_iter().enumerate() {
                table.raw_set(
                    i + 1,
                    lua.create_userdata(PlayerUd {
                        state: this.state.clone(),
                        id,
                    })?,
                )?;
            }
            Ok(table)
        });

        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            match key.as_str() {
                "LocalPlayer" => {
                    // Find or create LocalPlayer
                    let id = {
                        let mut scene = this.state.scene.borrow_mut();
                        if let Some(id) = scene.find_child(scene.root, "LocalPlayer") {
                            id
                        } else {
                            let id = scene.create("Player", "LocalPlayer", Some(scene.root));
                            id
                        }
                    };
                    Ok(LuaValue::UserData(lua.create_userdata(PlayerUd {
                        state: this.state.clone(),
                        id,
                    })?))
                }
                _ => Ok(LuaValue::Nil),
            }
        });
    }
}

impl UserData for PlayerUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("GetChildren", |lua, this: &Self, ()| {
            let ids = {
                let scene = this.state.scene.borrow();
                scene
                    .get(this.id)
                    .map(|i| i.children.clone())
                    .unwrap_or_default()
            };
            let table = lua.create_table()?;
            for (i, id) in ids.into_iter().enumerate() {
                table.raw_set(
                    i + 1,
                    lua.create_userdata(InstanceUd {
                        state: this.state.clone(),
                        id,
                    })?,
                )?;
            }
            Ok(table)
        });

        methods.add_method("LoadCharacter", |lua, this: &Self, ()| {
            let char_id = {
                let mut scene = this.state.scene.borrow_mut();
                let char_id = scene.create("Model", "Character", Some(this.id));
                let humanoid_id = scene.create("Humanoid", "Humanoid", Some(char_id));
                let _ = scene.set_property(humanoid_id, "MaxHealth", rbx_core::Value::Number(100.0));
                let _ = scene.set_property(humanoid_id, "Health", rbx_core::Value::Number(100.0));
                char_id
            };
            Ok(lua.create_userdata(InstanceUd {
                state: this.state.clone(),
                id: char_id,
            })?)
        });

        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            match key.as_str() {
                "Name" | "UserId" => {
                    let scene = this.state.scene.borrow();
                    Ok(scene
                        .get(this.id)
                        .map(|i| {
                            if key == "Name" {
                                LuaValue::String(lua.create_string(&i.name).unwrap())
                            } else {
                                LuaValue::Integer(i.name.len() as i64) // Stub UserId
                            }
                        })
                        .unwrap_or(LuaValue::Nil))
                }
                "Character" => {
                    let char_id = {
                        let scene = this.state.scene.borrow();
                        scene.find_child(this.id, "Character")
                    };
                    match char_id {
                        Some(id) => Ok(LuaValue::UserData(lua.create_userdata(InstanceUd {
                            state: this.state.clone(),
                            id,
                        })?)),
                        None => Ok(LuaValue::Nil),
                    }
                }
                _ => Ok(LuaValue::Nil),
            }
        });
    }
}

// ============================================================================
// UserInputService (input simulation)
// ============================================================================

#[derive(Clone)]
pub struct UserInputServiceUd {
    pub state: StateRef,
}

impl UserData for UserInputServiceUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("IsKeyDown", |_lua, _this: &Self, _key: String| Ok(false));

        methods.add_method(
            "SimulateInputBegin",
            |lua, this: &Self, (input_type, keycode): (String, Option<String>)| {
                let evt_name = "InputBegan";
                let key = lua.create_registry_value(format!("{:?}:{}", input_type, keycode.clone().unwrap_or_default()))?;
                let cid = this.state.add_input_connection(evt_name, key);
                Ok(lua.create_userdata(ConnectionUd {
                    state: this.state.clone(),
                    cid,
                })?)
            },
        );
    }
}

// ============================================================================
// Service registration
// ============================================================================

pub fn register_services(lua: &Lua, state: &StateRef) -> mlua::Result<()> {
    let globals = lua.globals();
    let game_tbl = globals.get::<Table>("game")?;

    // RunService
    game_tbl.set(
        "GetService",
        lua.create_function({
            let s = state.clone();
            move |lua, (_, name): (LuaValue, String)| {
                match name.as_str() {
                    "RunService" => Ok(LuaValue::UserData(
                        lua.create_userdata(RunServiceUd { state: s.clone() })?,
                    )),
                    "Players" => Ok(LuaValue::UserData(
                        lua.create_userdata(PlayersServiceUd { state: s.clone() })?,
                    )),
                    "UserInputService" => Ok(LuaValue::UserData(
                        lua.create_userdata(UserInputServiceUd { state: s.clone() })?,
                    )),
                    _ => Ok(LuaValue::Nil),
                }
            }
        })?,
    )?;

    Ok(())
}
