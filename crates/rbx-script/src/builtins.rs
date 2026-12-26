//! Runtime globals: logging, task scheduling helpers, `typeof`, sandbox hardening, `require` stub.

use std::time::Duration;

use mlua::{
    Function, Lua, MultiValue, Table, Value as LuaValue,
};

use crate::datatypes::{
    BrickColorUd, CFrameUd, Color3Ud, EnumItemUd, UDim2Ud, UDimUd, Vector2Ud, Vector3Ud,
};
use crate::instance::{ConnectionUd, EventUd, GameUd, InstanceUd};
use crate::state::{lua_tostring, StateRef};

fn rt(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

fn format_args(lua: &Lua, args: &MultiValue) -> String {
    args.iter()
        .map(|v| lua_tostring(lua, v))
        .collect::<Vec<_>>()
        .join("\t")
}

fn call_fn(func: &LuaValue, args: MultiValue) -> mlua::Result<MultiValue> {
    match func {
        LuaValue::Function(f) => f.call::<MultiValue>(args),
        _ => Err(rt(format!(
            "attempt to call a {} value",
            func.type_name()
        ))),
    }
}

fn split_spawn_args(args: MultiValue) -> (LuaValue, MultiValue) {
    let mut iter = args.into_iter();
    let first = iter.next().unwrap_or(LuaValue::Nil);
    let rest: Vec<LuaValue> = iter.collect();
    (first, MultiValue::from_vec(rest))
}

fn simulated_wait(state: &StateRef, sec: Option<f64>) -> f64 {
    let dt = state.advance_clock(sec.unwrap_or(0.0));
    // Simulated by default: only sleep for tiny delays so tests stay fast.
    if dt > 0.0 && dt <= 0.005 {
        std::thread::sleep(Duration::from_secs_f64(dt));
    }
    dt
}

fn setup_task(lua: &Lua, state: &StateRef) -> mlua::Result<Table> {
    let task = lua.create_table()?;

    let s = state.clone();
    task.set(
        "wait",
        lua.create_function(move |_lua, sec: Option<f64>| Ok(simulated_wait(&s, sec)))?,
    )?;

    let s = state.clone();
    task.set(
        "spawn",
        lua.create_function(move |_lua, args: MultiValue| {
            let (func, rest) = split_spawn_args(args);
            match call_fn(&func, rest) {
                Ok(values) => Ok(values),
                Err(err) => {
                    // Errors in spawned tasks are reported (logged) but do not abort the caller.
                    s.log(format!("[task.spawn error] {err}"));
                    Ok(MultiValue::new())
                }
            }
        })?,
    )?;

    task.set(
        "defer",
        lua.create_function(move |lua, args: MultiValue| {
            let (func, rest) = split_spawn_args(args);
            if let Err(err) = call_fn(&func, rest) {
                crate::state::get_state(lua).log(format!("[task.defer error] {err}"));
            }
            Ok(())
        })?,
    )?;

    let s = state.clone();
    task.set(
        "delay",
        lua.create_function(move |_lua, args: MultiValue| {
            let (first, mut rest_iter) = {
                let mut iter = args.into_iter();
                let first = iter.next().unwrap_or(LuaValue::Nil);
                let rest: Vec<LuaValue> = iter.collect();
                (first, rest.into_iter())
            };
            let sec = match first {
                LuaValue::Integer(i) => i as f64,
                LuaValue::Number(n) => n,
                _ => 0.0,
            };
            s.advance_clock(sec);
            let func = rest_iter.next().unwrap_or(LuaValue::Nil);
            let call_args: Vec<LuaValue> = rest_iter.collect();
            if let Err(err) = call_fn(&func, MultiValue::from_vec(call_args)) {
                s.log(format!("[task.delay error] {err}"));
            }
            Ok(())
        })?,
    )?;

    // `task.cancel` and `task.wait`-style helpers that don't need real threads.
    task.set(
        "cancel",
        lua.create_function(|_lua, _args: MultiValue| Ok(()))?,
    )?;

    Ok(task)
}

fn setup_typeof(lua: &Lua, state: &StateRef) -> mlua::Result<()> {
    let builtin_type: Function = lua.globals().get("type")?;
    let typeof_fn = lua.create_function(move |_lua, value: LuaValue| -> mlua::Result<String> {
        if let LuaValue::UserData(ud) = &value {
            if ud.is::<InstanceUd>() || ud.is::<GameUd>() {
                return Ok("Instance".to_string());
            }
            if ud.is::<Vector3Ud>() {
                return Ok("Vector3".to_string());
            }
            if ud.is::<Vector2Ud>() {
                return Ok("Vector2".to_string());
            }
            if ud.is::<Color3Ud>() {
                return Ok("Color3".to_string());
            }
            if ud.is::<CFrameUd>() {
                return Ok("CFrame".to_string());
            }
            if ud.is::<UDimUd>() {
                return Ok("UDim".to_string());
            }
            if ud.is::<UDim2Ud>() {
                return Ok("UDim2".to_string());
            }
            if ud.is::<BrickColorUd>() {
                return Ok("BrickColor".to_string());
            }
            if ud.is::<EnumItemUd>() {
                return Ok("EnumItem".to_string());
            }
            if ud.is::<EventUd>() {
                return Ok("RBXScriptSignal".to_string());
            }
            if ud.is::<ConnectionUd>() {
                return Ok("RBXScriptConnection".to_string());
            }
        }
        builtin_type.call::<String>(value)
    })?;
    let _ = state;
    lua.globals().set("typeof", typeof_fn)?;
    Ok(())
}

pub fn register(lua: &Lua, state: &StateRef) -> mlua::Result<()> {
    let globals = lua.globals();

    // ---- print / warn capture -------------------------------------------------------------
    let s = state.clone();
    globals.set(
        "print",
        lua.create_function(move |lua, args: MultiValue| {
            let line = format_args(lua, &args);
            s.log(line);
            Ok(())
        })?,
    )?;

    let s = state.clone();
    globals.set(
        "warn",
        lua.create_function(move |lua, args: MultiValue| {
            let line = format_args(lua, &args);
            s.log(format!("WARN: {line}"));
            Ok(())
        })?,
    )?;

    // ---- task library & legacy aliases ----------------------------------------------------
    let task = setup_task(lua, state)?;
    globals.set("task", task)?;

    let s = state.clone();
    globals.set(
        "wait",
        lua.create_function(move |_lua, sec: Option<f64>| Ok(simulated_wait(&s, sec)))?,
    )?;

    globals.set(
        "spawn",
        lua.create_function(move |lua, args: MultiValue| {
            let (func, rest) = split_spawn_args(args);
            if let Err(err) = call_fn(&func, rest) {
                crate::state::get_state(lua).log(format!("[spawn error] {err}"));
            }
            Ok(())
        })?,
    )?;

    let s = state.clone();
    globals.set(
        "delay",
        lua.create_function(move |_lua, args: MultiValue| {
            let mut iter = args.into_iter();
            let first = iter.next().unwrap_or(LuaValue::Nil);
            let sec = match first {
                LuaValue::Integer(i) => i as f64,
                LuaValue::Number(n) => n,
                _ => 0.0,
            };
            s.advance_clock(sec);
            let func = iter.next().unwrap_or(LuaValue::Nil);
            let rest: Vec<LuaValue> = iter.collect();
            if let Err(err) = call_fn(&func, MultiValue::from_vec(rest)) {
                s.log(format!("[delay error] {err}"));
            }
            Ok(())
        })?,
    )?;

    // Simulated clock helpers.
    let s = state.clone();
    globals.set(
        "time",
        lua.create_function(move |_lua, ()| Ok(s.clock()))?,
    )?;
    let s = state.clone();
    globals.set(
        "tick",
        lua.create_function(move |_lua, ()| Ok(s.clock()))?,
    )?;
    let s = state.clone();
    globals.set(
        "elapsedTime",
        lua.create_function(move |_lua, ()| Ok(s.clock()))?,
    )?;

    // ---- require stub (sandbox: no module loading) ----------------------------------------
    globals.set(
        "require",
        lua.create_function(|_lua, _args: MultiValue| -> mlua::Result<LuaValue> {
            Err(rt("require is not available in the Roblox sandbox (module not found)"))
        })?,
    )?;

    // ---- sandbox hardening ----------------------------------------------------------------
    for name in ["io", "dofile", "loadfile", "loadstring"] {
        let _ = globals.set(name, LuaValue::Nil);
    }
    if let Ok(package) = globals.get::<Table>("package") {
        let _ = package.set("loadlib", LuaValue::Nil);
        let _ = package.set("load", LuaValue::Nil);
        let _ = globals.set("package", LuaValue::Nil);
    }
    if let Ok(os) = globals.get::<Table>("os") {
        for name in [
            "execute",
            "remove",
            "rename",
            "tmpname",
            "exit",
            "getenv",
            "setlocale",
        ] {
            let _ = os.set(name, LuaValue::Nil);
        }
    }

    // ---- typeof ---------------------------------------------------------------------------
    setup_typeof(lua, state)?;

    // ---- simulated-time formatting sanity (kept internal) ---------------------------------
        Ok(())
}
