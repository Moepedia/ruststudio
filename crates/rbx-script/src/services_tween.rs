//! TweenService & TweenInfo for property animation.

use mlua::{
    AnyUserData, Function, Lua, MetaMethod, Table, UserData, UserDataMethods, Value as LuaValue,
};

use crate::instance::InstanceUd;
use crate::state::{get_state, StateRef, value_as_f64};

fn rt(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

// ============================================================================
// TweenInfo datatype
// ============================================================================

#[derive(Clone, Debug)]
pub struct TweenInfoUd {
    pub duration: f64,
    pub easing_style: String,  // "Linear", "Quad", "Cubic", etc.
    pub easing_direction: String, // "In", "Out", "InOut"
    pub repeat_count: i32,
    pub reverses: bool,
    pub delay: f64,
}

impl TweenInfoUd {
    pub fn linear_easing(t: f64) -> f64 {
        t
    }

    pub fn quad_in(t: f64) -> f64 {
        t * t
    }

    pub fn quad_out(t: f64) -> f64 {
        1.0 - (1.0 - t) * (1.0 - t)
    }

    pub fn quad_inout(t: f64) -> f64 {
        if t < 0.5 {
            2.0 * t * t
        } else {
            1.0 - 2.0 * (1.0 - t) * (1.0 - t)
        }
    }

    pub fn ease(&self, t: f64) -> f64 {
        let eased = match self.easing_style.as_str() {
            "Quad" => match self.easing_direction.as_str() {
                "In" => Self::quad_in(t),
                "Out" => Self::quad_out(t),
                "InOut" => Self::quad_inout(t),
                _ => t,
            },
            _ => t,
        };
        eased.clamp(0.0, 1.0)
    }
}

impl UserData for TweenInfoUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |_lua, this: &Self, key: String| {
            match key.as_str() {
                "Duration" => Ok(LuaValue::Number(this.duration)),
                "EasingStyle" => Ok(LuaValue::String(_lua.create_string(&this.easing_style)?)),
                "EasingDirection" => Ok(LuaValue::String(_lua.create_string(&this.easing_direction)?)),
                "RepeatCount" => Ok(LuaValue::Integer(this.repeat_count as i64)),
                "Reverses" => Ok(LuaValue::Boolean(this.reverses)),
                "Delay" => Ok(LuaValue::Number(this.delay)),
                _ => Ok(LuaValue::Nil),
            }
        });
    }
}

// ============================================================================
// Tween object (animates properties)
// ============================================================================

#[derive(Clone)]
pub struct TweenUd {
    pub state: StateRef,
    pub instance_id: rbx_core::InstanceId,
    pub info: TweenInfoUd,
    pub properties: std::collections::BTreeMap<String, rbx_core::Value>,
    pub elapsed: std::cell::Cell<f64>,
    pub is_playing: std::cell::Cell<bool>,
}

impl UserData for TweenUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Play", |_lua, this: &Self, ()| {
            this.is_playing.set(true);
            this.elapsed.set(0.0);
            Ok(())
        });

        methods.add_method("Pause", |_lua, this: &Self, ()| {
            this.is_playing.set(false);
            Ok(())
        });

        methods.add_method("Resume", |_lua, this: &Self, ()| {
            this.is_playing.set(true);
            Ok(())
        });

        methods.add_method("Cancel", |_lua, this: &Self, ()| {
            this.is_playing.set(false);
            this.elapsed.set(0.0);
            Ok(())
        });

        methods.add_meta_method(MetaMethod::Index, |_lua, this: &Self, key: String| {
            match key.as_str() {
                "PlaybackState" => {
                    let state = if this.is_playing.get() {
                        "Playing"
                    } else {
                        "Paused"
                    };
                    Ok(LuaValue::String(_lua.create_string(state)?))
                }
                "Instance" => Ok(LuaValue::UserData(
                    _lua.create_userdata(InstanceUd {
                        state: this.state.clone(),
                        id: this.instance_id,
                    })?,
                )),
                "TweenInfo" => Ok(LuaValue::UserData(_lua.create_userdata(this.info.clone())?)),
                _ => Ok(LuaValue::Nil),
            }
        });
    }
}

// ============================================================================
// TweenService
// ============================================================================

#[derive(Clone)]
pub struct TweenServiceUd {
    pub state: StateRef,
}

impl UserData for TweenServiceUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method(
            "Create",
            |lua, this: &Self, (instance_ud, info_ud, properties_tbl): (AnyUserData, AnyUserData, Table)| {
                let instance = instance_ud
                    .borrow::<InstanceUd>()
                    .map_err(|_| rt("TweenService.Create expects Instance"))?
                    .clone();

                let info = info_ud
                    .borrow::<TweenInfoUd>()
                    .map_err(|_| rt("TweenService.Create expects TweenInfo"))?
                    .clone();

                let mut props = std::collections::BTreeMap::new();
                for pair in properties_tbl.pairs::<String, LuaValue>() {
                    if let Ok((k, v)) = pair {
                        let rbx_val = crate::state::lua_to_rbx(lua, &this.state, &v)?;
                        props.insert(k, rbx_val);
                    }
                }

                Ok(lua.create_userdata(TweenUd {
                    state: this.state.clone(),
                    instance_id: instance.id,
                    info,
                    properties: props,
                    elapsed: std::cell::Cell::new(0.0),
                    is_playing: std::cell::Cell::new(false),
                })?)
            },
        );
    }
}

// ============================================================================
// TweenInfo constructor (global)
// ============================================================================

pub fn register_tween_service(lua: &Lua, state: &StateRef) -> mlua::Result<()> {
    let globals = lua.globals();

    // TweenInfo.new(duration, [easingStyle, easingDirection, repeatCount, reverses, delay])
    let t = lua.create_table()?;
    let s = state.clone();
    t.set(
        "new",
        lua.create_function(move |lua, args: mlua::MultiValue| {
            let values: Vec<LuaValue> = args.into_iter().collect();

            let duration = if let Some(LuaValue::Number(d)) = values.get(0) {
                *d
            } else if let Some(LuaValue::Integer(d)) = values.get(0) {
                *d as f64
            } else {
                return Err(rt("TweenInfo.new requires duration as first arg"));
            };

            let easing_style = if let Some(LuaValue::String(s)) = values.get(1) {
                s.to_string_lossy().to_string()
            } else {
                "Linear".to_string()
            };

            let easing_direction = if let Some(LuaValue::String(s)) = values.get(2) {
                s.to_string_lossy().to_string()
            } else {
                "InOut".to_string()
            };

            let repeat_count = if let Some(v) = values.get(3) {
                value_as_f64(v).map(|n| n as i32).unwrap_or(0)
            } else {
                0
            };

            let reverses = if let Some(LuaValue::Boolean(b)) = values.get(4) {
                *b
            } else {
                false
            };

            let delay = if let Some(v) = values.get(5) {
                value_as_f64(v).unwrap_or(0.0)
            } else {
                0.0
            };

            Ok(lua.create_userdata(TweenInfoUd {
                duration,
                easing_style,
                easing_direction,
                repeat_count,
                reverses,
                delay,
            })?)
        })?,
    )?;
    globals.set("TweenInfo", t)?;

    // TweenService via game:GetService
    let service = lua.create_userdata(TweenServiceUd {
        state: state.clone(),
    })?;
    
    // Inject into game:GetService metatable
    if let Ok(game) = globals.get::<Table>("game") {
        if let Ok(mt) = game.metatable() {
            if let Ok(get_service) = mt.get::<Function>("__index") {
                // Wrap existing GetService
                let old_get_service = get_service;
                let svc = service.clone();
                let s = state.clone();
                mt.set(
                    "__index",
                    lua.create_function(move |lua, (game_tbl, name): (Table, String)| {
                        if name == "TweenService" {
                            return Ok(LuaValue::UserData(
                                lua.create_userdata(TweenServiceUd { state: s.clone() })?,
                            ));
                        }
                        old_get_service.call::<LuaValue>((game_tbl, name))
                    })?,
                )?;
            }
        }
    }

    Ok(())
}
