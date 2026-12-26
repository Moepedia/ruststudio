//! Roblox-like Lua datatypes: Vector3, Vector2, Color3, CFrame, UDim, UDim2, BrickColor, Enum.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{
    AnyUserData, Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value as LuaValue,
};

use crate::state::{format_number, value_as_f64};

fn ud<T: UserData + 'static>(lua: &Lua, value: T) -> mlua::Result<LuaValue> {
    Ok(LuaValue::UserData(lua.create_userdata(value)?))
}

fn rt(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

fn borrow_vec3(ud: &AnyUserData, op: &str) -> mlua::Result<[f32; 3]> {
    ud.borrow::<Vector3Ud>()
        .map(|v| v.0)
        .map_err(|_| rt(format!("bad argument to '{op}' (Vector3 expected)")))
}

fn fmt3(v: [f32; 3]) -> String {
    format!(
        "{}, {}, {}",
        format_number(v[0] as f64),
        format_number(v[1] as f64),
        format_number(v[2] as f64)
    )
}

// ---------------------------------------------------------------------------------------------
// Vector3
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector3Ud(pub [f32; 3]);

impl Vector3Ud {
    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }
    fn magnitude(a: [f32; 3]) -> f32 {
        Self::dot(a, a).sqrt()
    }
    fn unit(a: [f32; 3]) -> [f32; 3] {
        let m = Self::magnitude(a);
        if m == 0.0 {
            [0.0; 3]
        } else {
            [a[0] / m, a[1] / m, a[2] / m]
        }
    }
}

impl UserData for Vector3Ud {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Lerp", |lua, this: &Self, (other, t): (AnyUserData, f64)| {
            let b = borrow_vec3(&other, "Lerp")?;
            let a = this.0;
            let t = t as f32;
            ud(
                lua,
                Vector3Ud([
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ]),
            )
        });
        methods.add_method("Dot", |_lua, this: &Self, other: AnyUserData| {
            let b = borrow_vec3(&other, "Dot")?;
            Ok(Self::dot(this.0, b) as f64)
        });
        methods.add_method("Cross", |lua, this: &Self, other: AnyUserData| {
            let b = borrow_vec3(&other, "Cross")?;
            ud(lua, Vector3Ud(Self::cross(this.0, b)))
        });
        methods.add_method("Distance", |_lua, this: &Self, other: AnyUserData| {
            let b = borrow_vec3(&other, "Distance")?;
            let d = [this.0[0] - b[0], this.0[1] - b[1], this.0[2] - b[2]];
            Ok(Self::magnitude(d) as f64)
        });
        methods.add_method("Abs", |lua, this: &Self, ()| {
            ud(
                lua,
                Vector3Ud([this.0[0].abs(), this.0[1].abs(), this.0[2].abs()]),
            )
        });
        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            let [x, y, z] = this.0;
            match key.as_str() {
                "X" => Ok(LuaValue::Number(x as f64)),
                "Y" => Ok(LuaValue::Number(y as f64)),
                "Z" => Ok(LuaValue::Number(z as f64)),
                "Magnitude" => Ok(LuaValue::Number(Self::magnitude(this.0) as f64)),
                "Unit" => ud(lua, Vector3Ud(Self::unit(this.0))),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Add, |lua, (a, b): (LuaValue, LuaValue)| {
            let x = vec3_from(&a).ok_or_else(|| rt("Vector3 + expects Vector3 operands"))?;
            let y = vec3_from(&b).ok_or_else(|| rt("Vector3 + expects Vector3 operands"))?;
            ud(
                lua,
                Vector3Ud([x[0] + y[0], x[1] + y[1], x[2] + y[2]]),
            )
        });
        methods.add_meta_function(MetaMethod::Sub, |lua, (a, b): (LuaValue, LuaValue)| {
            let x = vec3_from(&a).ok_or_else(|| rt("Vector3 - expects Vector3 operands"))?;
            let y = vec3_from(&b).ok_or_else(|| rt("Vector3 - expects Vector3 operands"))?;
            ud(
                lua,
                Vector3Ud([x[0] - y[0], x[1] - y[1], x[2] - y[2]]),
            )
        });
        methods.add_meta_function(
            MetaMethod::Mul,
            |lua, (a, b): (LuaValue, LuaValue)| match (vec3_from(&a), vec3_from(&b)) {
                (Some(x), Some(y)) => ud(
                    lua,
                    Vector3Ud([x[0] * y[0], x[1] * y[1], x[2] * y[2]]),
                ),
                (Some(x), None) => {
                    let s = value_as_f64(&b).ok_or_else(|| rt("Vector3 * expects Vector3 or number"))? as f32;
                    ud(lua, Vector3Ud([x[0] * s, x[1] * s, x[2] * s]))
                }
                (None, Some(y)) => {
                    let s = value_as_f64(&a).ok_or_else(|| rt("Vector3 * expects Vector3 or number"))? as f32;
                    ud(lua, Vector3Ud([y[0] * s, y[1] * s, y[2] * s]))
                }
                _ => Err(rt("Vector3 * expects Vector3 or number")),
            },
        );
        methods.add_meta_function(
            MetaMethod::Div,
            |lua, (a, b): (LuaValue, LuaValue)| match (vec3_from(&a), vec3_from(&b)) {
                (Some(x), Some(y)) => ud(
                    lua,
                    Vector3Ud([x[0] / y[0], x[1] / y[1], x[2] / y[2]]),
                ),
                (Some(x), None) => {
                    let s = value_as_f64(&b).ok_or_else(|| rt("Vector3 / expects Vector3 or number"))? as f32;
                    ud(lua, Vector3Ud([x[0] / s, x[1] / s, x[2] / s]))
                }
                _ => Err(rt("Vector3 / expects Vector3 or number")),
            },
        );
        methods.add_meta_method(MetaMethod::Unm, |lua, this: &Self, ()| {
            ud(
                lua,
                Vector3Ud([-this.0[0], -this.0[1], -this.0[2]]),
            )
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            Ok(match (vec3_from(&a), vec3_from(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(fmt3(this.0))
        });
    }
}

fn vec3_from(v: &LuaValue) -> Option<[f32; 3]> {
    if let LuaValue::UserData(ud) = v {
        ud.borrow::<Vector3Ud>().ok().map(|x| x.0)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------------------------
// Vector2
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector2Ud(pub [f32; 2]);

impl Vector2Ud {
    fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
        a[0] * b[0] + a[1] * b[1]
    }
    fn magnitude(a: [f32; 2]) -> f32 {
        Self::dot(a, a).sqrt()
    }
    fn unit(a: [f32; 2]) -> [f32; 2] {
        let m = Self::magnitude(a);
        if m == 0.0 {
            [0.0; 2]
        } else {
            [a[0] / m, a[1] / m]
        }
    }
}

fn vec2_from(v: &LuaValue) -> Option<[f32; 2]> {
    if let LuaValue::UserData(ud) = v {
        ud.borrow::<Vector2Ud>().ok().map(|x| x.0)
    } else {
        None
    }
}

impl UserData for Vector2Ud {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Lerp", |lua, this: &Self, (other, t): (AnyUserData, f64)| {
            let b = other
                .borrow::<Vector2Ud>()
                .map_err(|_| rt("bad argument to 'Lerp' (Vector2 expected)"))?
                .0;
            let a = this.0;
            let t = t as f32;
            ud(
                lua,
                Vector2Ud([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]),
            )
        });
        methods.add_method("Dot", |_lua, this: &Self, other: AnyUserData| {
            let b = other
                .borrow::<Vector2Ud>()
                .map_err(|_| rt("bad argument to 'Dot' (Vector2 expected)"))?
                .0;
            Ok(Self::dot(this.0, b) as f64)
        });
        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            let [x, y] = this.0;
            match key.as_str() {
                "X" => Ok(LuaValue::Number(x as f64)),
                "Y" => Ok(LuaValue::Number(y as f64)),
                "Magnitude" => Ok(LuaValue::Number(Self::magnitude(this.0) as f64)),
                "Unit" => ud(lua, Vector2Ud(Self::unit(this.0))),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Add, |lua, (a, b): (LuaValue, LuaValue)| {
            let x = vec2_from(&a).ok_or_else(|| rt("Vector2 + expects Vector2 operands"))?;
            let y = vec2_from(&b).ok_or_else(|| rt("Vector2 + expects Vector2 operands"))?;
            ud(lua, Vector2Ud([x[0] + y[0], x[1] + y[1]]))
        });
        methods.add_meta_function(MetaMethod::Sub, |lua, (a, b): (LuaValue, LuaValue)| {
            let x = vec2_from(&a).ok_or_else(|| rt("Vector2 - expects Vector2 operands"))?;
            let y = vec2_from(&b).ok_or_else(|| rt("Vector2 - expects Vector2 operands"))?;
            ud(lua, Vector2Ud([x[0] - y[0], x[1] - y[1]]))
        });
        methods.add_meta_function(
            MetaMethod::Mul,
            |lua, (a, b): (LuaValue, LuaValue)| match (vec2_from(&a), vec2_from(&b)) {
                (Some(x), Some(y)) => ud(lua, Vector2Ud([x[0] * y[0], x[1] * y[1]])),
                (Some(x), None) => {
                    let s = value_as_f64(&b).ok_or_else(|| rt("Vector2 * expects Vector2 or number"))? as f32;
                    ud(lua, Vector2Ud([x[0] * s, x[1] * s]))
                }
                (None, Some(y)) => {
                    let s = value_as_f64(&a).ok_or_else(|| rt("Vector2 * expects Vector2 or number"))? as f32;
                    ud(lua, Vector2Ud([y[0] * s, y[1] * s]))
                }
                _ => Err(rt("Vector2 * expects Vector2 or number")),
            },
        );
        methods.add_meta_function(
            MetaMethod::Div,
            |lua, (a, b): (LuaValue, LuaValue)| match (vec2_from(&a), vec2_from(&b)) {
                (Some(x), Some(y)) => ud(lua, Vector2Ud([x[0] / y[0], x[1] / y[1]])),
                (Some(x), None) => {
                    let s = value_as_f64(&b).ok_or_else(|| rt("Vector2 / expects Vector2 or number"))? as f32;
                    ud(lua, Vector2Ud([x[0] / s, x[1] / s]))
                }
                _ => Err(rt("Vector2 / expects Vector2 or number")),
            },
        );
        methods.add_meta_method(MetaMethod::Unm, |lua, this: &Self, ()| {
            ud(lua, Vector2Ud([-this.0[0], -this.0[1]]))
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            Ok(match (vec2_from(&a), vec2_from(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(format!(
                "{}, {}",
                format_number(this.0[0] as f64),
                format_number(this.0[1] as f64)
            ))
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Color3
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color3Ud(pub [f32; 3]);

fn color3_from(v: &LuaValue) -> Option<[f32; 3]> {
    if let LuaValue::UserData(ud) = v {
        if let Ok(c) = ud.borrow::<Color3Ud>() {
            return Some(c.0);
        }
        if let Ok(c) = ud.borrow::<BrickColorUd>() {
            return Some(c.color);
        }
    }
    None
}

impl UserData for Color3Ud {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Lerp", |lua, this: &Self, (other, t): (AnyUserData, f64)| {
            let b = other
                .borrow::<Color3Ud>()
                .map_err(|_| rt("bad argument to 'Lerp' (Color3 expected)"))?
                .0;
            let a = this.0;
            let t = t as f32;
            ud(
                lua,
                Color3Ud([
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ]),
            )
        });
        methods.add_meta_method(MetaMethod::Index, |_lua, this: &Self, key: String| {
            match key.as_str() {
                "R" => Ok(LuaValue::Number(this.0[0] as f64)),
                "G" => Ok(LuaValue::Number(this.0[1] as f64)),
                "B" => Ok(LuaValue::Number(this.0[2] as f64)),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            Ok(match (color3_from(&a), color3_from(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(fmt3(this.0))
        });
    }
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> [f32; 3] {
    let h = ((h % 1.0) + 1.0) % 1.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match (i as i32).rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [r as f32, g as f32, b as f32]
}

// ---------------------------------------------------------------------------------------------
// CFrame (minimal: position + identity rotation)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CFrameUd {
    pub pos: [f32; 3],
}

impl UserData for CFrameUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("GetPosition", |lua, this: &Self, ()| {
            ud(lua, Vector3Ud(this.pos))
        });
        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            match key.as_str() {
                "Position" | "p" => ud(lua, Vector3Ud(this.pos)),
                "X" => Ok(LuaValue::Number(this.pos[0] as f64)),
                "Y" => Ok(LuaValue::Number(this.pos[1] as f64)),
                "Z" => Ok(LuaValue::Number(this.pos[2] as f64)),
                "LookVector" => ud(lua, Vector3Ud([0.0, 0.0, -1.0])),
                "UpVector" => ud(lua, Vector3Ud([0.0, 1.0, 0.0])),
                "RightVector" => ud(lua, Vector3Ud([1.0, 0.0, 0.0])),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(
            MetaMethod::Mul,
            |lua, (a, b): (LuaValue, LuaValue)| {
                let cf = cframe_from(&a).ok_or_else(|| rt("CFrame * expects a CFrame on the left"))?;
                if let Some(v) = vec3_from(&b) {
                    return ud(
                        lua,
                        Vector3Ud([cf[0] + v[0], cf[1] + v[1], cf[2] + v[2]]),
                    );
                }
                if let Some(cf2) = cframe_from(&b) {
                    return ud(
                        lua,
                        CFrameUd {
                            pos: [cf[0] + cf2[0], cf[1] + cf2[1], cf[2] + cf2[2]],
                        },
                    );
                }
                Err(rt("CFrame * expects CFrame or Vector3"))
            },
        );
        methods.add_meta_function(
            MetaMethod::Add,
            |lua, (a, b): (LuaValue, LuaValue)| {
                let cf = cframe_from(&a).ok_or_else(|| rt("CFrame + expects a CFrame on the left"))?;
                let v = vec3_from(&b).ok_or_else(|| rt("CFrame + expects Vector3"))?;
                ud(
                    lua,
                    CFrameUd {
                        pos: [cf[0] + v[0], cf[1] + v[1], cf[2] + v[2]],
                    },
                )
            },
        );
        methods.add_meta_function(
            MetaMethod::Sub,
            |lua, (a, b): (LuaValue, LuaValue)| {
                let cf = cframe_from(&a).ok_or_else(|| rt("CFrame - expects a CFrame on the left"))?;
                let v = vec3_from(&b).ok_or_else(|| rt("CFrame - expects Vector3"))?;
                ud(
                    lua,
                    CFrameUd {
                        pos: [cf[0] - v[0], cf[1] - v[1], cf[2] - v[2]],
                    },
                )
            },
        );
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            Ok(match (cframe_from(&a), cframe_from(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(fmt3(this.pos))
        });
    }
}

fn cframe_from(v: &LuaValue) -> Option<[f32; 3]> {
    if let LuaValue::UserData(ud) = v {
        ud.borrow::<CFrameUd>().ok().map(|c| c.pos)
    } else {
        None
    }
}

fn cframe_from_args(args: &[LuaValue]) -> mlua::Result<[f32; 3]> {
    if args.is_empty() || matches!(args[0], LuaValue::Nil) {
        return Ok([0.0; 3]);
    }
    if let Some(v) = vec3_from(&args[0]) {
        return Ok(v);
    }
    let mut pos = [0.0f32; 3];
    for (i, slot) in pos.iter_mut().enumerate() {
        if let Some(arg) = args.get(i) {
            if !matches!(arg, LuaValue::Nil) {
                *slot = value_as_f64(arg)
                    .ok_or_else(|| rt("CFrame.new expects numbers or a Vector3"))?
                    as f32;
            }
        }
    }
    Ok(pos)
}

// ---------------------------------------------------------------------------------------------
// UDim / UDim2
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UDimUd {
    pub scale: f32,
    pub offset: f32,
}

impl UserData for UDimUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |_lua, this: &Self, key: String| {
            match key.as_str() {
                "Scale" => Ok(LuaValue::Number(this.scale as f64)),
                "Offset" => Ok(LuaValue::Number(this.offset as f64)),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            Ok(match (udim_from(&a), udim_from(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(format!(
                "{}, {}",
                format_number(this.scale as f64),
                format_number(this.offset as f64)
            ))
        });
    }
}

fn udim_from(v: &LuaValue) -> Option<(f32, f32)> {
    if let LuaValue::UserData(ud) = v {
        ud.borrow::<UDimUd>().ok().map(|u| (u.scale, u.offset))
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UDim2Ud {
    pub x: UDimUd,
    pub y: UDimUd,
}

impl UserData for UDim2Ud {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            match key.as_str() {
                "X" | "Width" => ud(lua, this.x),
                "Y" | "Height" => ud(lua, this.y),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            Ok(match (udim2_from(&a), udim2_from(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(format!(
                "{}, {}, {}, {}",
                format_number(this.x.scale as f64),
                format_number(this.x.offset as f64),
                format_number(this.y.scale as f64),
                format_number(this.y.offset as f64)
            ))
        });
    }
}

fn udim2_from(v: &LuaValue) -> Option<(UDimUd, UDimUd)> {
    if let LuaValue::UserData(ud) = v {
        ud.borrow::<UDim2Ud>().ok().map(|u| (u.x, u.y))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------------------------
// BrickColor
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct BrickColorUd {
    pub name: String,
    pub color: [f32; 3],
    pub number: i64,
}

const BRICK_PALETTE: &[(&str, [f32; 3], i64)] = &[
    ("White", [0.95, 0.95, 0.95], 1),
    ("Medium stone grey", [0.64, 0.64, 0.64], 194),
    ("Dark stone grey", [0.39, 0.39, 0.39], 199),
    ("Really black", [0.11, 0.11, 0.11], 1003),
    ("Black", [0.11, 0.11, 0.11], 26),
    ("Bright red", [0.77, 0.16, 0.11], 21),
    ("Really red", [0.78, 0.10, 0.10], 1004),
    ("Bright green", [0.29, 0.69, 0.16], 37),
    ("Bright blue", [0.05, 0.41, 0.67], 23),
    ("Really blue", [0.10, 0.20, 0.78], 1009),
    ("Bright yellow", [0.96, 0.85, 0.11], 24),
    ("Bright orange", [0.85, 0.44, 0.05], 106),
    ("Bright violet", [0.42, 0.20, 0.64], 29),
    ("Cyan", [0.17, 0.68, 0.80], 107),
    ("Magenta", [0.67, 0.18, 0.60], 108),
    ("Brown", [0.41, 0.25, 0.12], 38),
    ("Red", [0.77, 0.16, 0.11], 21),
    ("Green", [0.29, 0.69, 0.16], 37),
    ("Blue", [0.05, 0.41, 0.67], 23),
    ("Yellow", [0.96, 0.85, 0.11], 24),
    ("Gray", [0.64, 0.64, 0.64], 194),
    ("Grey", [0.64, 0.64, 0.64], 194),
];

impl UserData for BrickColorUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |lua, this: &Self, key: String| {
            match key.as_str() {
                "Name" => Ok(LuaValue::String(lua.create_string(&this.name)?)),
                "Color" => ud(lua, Color3Ud(this.color)),
                "Number" => Ok(LuaValue::Integer(this.number)),
                "R" => Ok(LuaValue::Number(this.color[0] as f64)),
                "G" => Ok(LuaValue::Number(this.color[1] as f64)),
                "B" => Ok(LuaValue::Number(this.color[2] as f64)),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            let get = |v: &LuaValue| match v {
                LuaValue::UserData(ud) => ud.borrow::<BrickColorUd>().ok().map(|c| (c.name.clone(), c.color, c.number)),
                _ => None,
            };
            Ok(match (get(&a), get(&b)) {
                (Some(x), Some(y)) => x.2 == y.2,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(this.name.clone())
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Enum
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct EnumItemUd {
    pub enum_name: String,
    pub item_name: String,
}

impl EnumItemUd {
    pub fn value(&self) -> i64 {
        // Stable FNV-1a hash so values are deterministic across runs.
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in self
            .enum_name
            .bytes()
            .chain(std::iter::once(b'.'))
            .chain(self.item_name.bytes())
        {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        (hash % 1_000_000) as i64 + 1
    }
}

impl UserData for EnumItemUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |_lua, this: &Self, key: String| {
            match key.as_str() {
                "Name" => Ok(LuaValue::String(
                    _lua.create_string(&this.item_name)?,
                )),
                "Value" => Ok(LuaValue::Integer(this.value())),
                "EnumType" => Ok(LuaValue::String(
                    _lua.create_string(&this.enum_name)?,
                )),
                _ => Ok(LuaValue::Nil),
            }
        });
        methods.add_meta_function(MetaMethod::Eq, |_lua, (a, b): (LuaValue, LuaValue)| {
            let get = |v: &LuaValue| match v {
                LuaValue::UserData(ud) => ud
                    .borrow::<EnumItemUd>()
                    .ok()
                    .map(|e| (e.enum_name.clone(), e.item_name.clone())),
                _ => None,
            };
            Ok(match (get(&a), get(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => false,
            })
        });
        methods.add_meta_method(MetaMethod::ToString, |_lua, this: &Self, ()| {
            Ok(format!("Enum.{}.{}", this.enum_name, this.item_name))
        });
    }
}

fn create_enum_table(lua: &Lua) -> mlua::Result<Table> {
    type Cache = Rc<RefCell<HashMap<String, Table>>>;
    let cache: Cache = Rc::new(RefCell::new(HashMap::new()));

    let enum_meta = lua.create_table()?;
    let cache_index = cache.clone();
    enum_meta.set(
        "__index",
        lua.create_function(move |lua, (_t, key): (Table, String)| -> mlua::Result<Table> {
            if let Some(existing) = cache_index.borrow().get(&key) {
                return Ok(existing.clone());
            }
            let item_meta = lua.create_table()?;
            let enum_name = key.clone();
            item_meta.set(
                "__index",
                lua.create_function(move |_lua, (_t, item): (Table, String)| -> mlua::Result<EnumItemUd> {
                    Ok(EnumItemUd {
                        enum_name: enum_name.clone(),
                        item_name: item,
                    })
                })?,
            )?;
            item_meta.set(
                "__newindex",
                lua.create_function(|_lua, _args: MultiValue| -> mlua::Result<()> {
                    Err(rt("Enum tables are read-only"))
                })?,
            )?;
            let enum_table = lua.create_table()?;
            enum_table.set_metatable(Some(item_meta))?;
            cache_index.borrow_mut().insert(key, enum_table.clone());
            Ok(enum_table)
        })?,
    )?;
    let enum_table = lua.create_table()?;
    enum_table.set_metatable(Some(enum_meta))?;
    Ok(enum_table)
}

// ---------------------------------------------------------------------------------------------
// Global registration
// ---------------------------------------------------------------------------------------------

pub fn register(lua: &Lua) -> mlua::Result<()> {
    let g = lua.globals();

    // Vector3
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|lua, (x, y, z): (Option<f64>, Option<f64>, Option<f64>)| {
            ud(
                lua,
                Vector3Ud([
                    x.unwrap_or(0.0) as f32,
                    y.unwrap_or(0.0) as f32,
                    z.unwrap_or(0.0) as f32,
                ]),
            )
        })?,
    )?;
    g.set("Vector3", t)?;

    // Vector2
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|lua, (x, y): (Option<f64>, Option<f64>)| {
            ud(
                lua,
                Vector2Ud([x.unwrap_or(0.0) as f32, y.unwrap_or(0.0) as f32]),
            )
        })?,
    )?;
    g.set("Vector2", t)?;

    // Color3
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|lua, (r, g, b): (Option<f64>, Option<f64>, Option<f64>)| {
            ud(
                lua,
                Color3Ud([
                    r.unwrap_or(0.0) as f32,
                    g.unwrap_or(0.0) as f32,
                    b.unwrap_or(0.0) as f32,
                ]),
            )
        })?,
    )?;
    t.set(
        "fromRGB",
        lua.create_function(|lua, (r, g, b): (f64, f64, f64)| {
            let c = |v: f64| (v / 255.0).clamp(0.0, 1.0) as f32;
            ud(lua, Color3Ud([c(r), c(g), c(b)]))
        })?,
    )?;
    t.set(
        "fromHSV",
        lua.create_function(|lua, (h, s, v): (f64, f64, f64)| {
            ud(lua, Color3Ud(hsv_to_rgb(h, s, v)))
        })?,
    )?;
    t.set(
        "fromHex",
        lua.create_function(|lua, hex: String| {
            let h = hex.trim_start_matches('#');
            if h.len() != 6 {
                return Err(rt("Color3.fromHex expects a 6-digit hex string"));
            }
            let r = u8::from_str_radix(&h[0..2], 16).map_err(|_| rt("invalid hex string"))?;
            let g = u8::from_str_radix(&h[2..4], 16).map_err(|_| rt("invalid hex string"))?;
            let b = u8::from_str_radix(&h[4..6], 16).map_err(|_| rt("invalid hex string"))?;
            ud(
                lua,
                Color3Ud([
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                ]),
            )
        })?,
    )?;
    g.set("Color3", t)?;

    // CFrame
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|lua, args: MultiValue| {
            let values: Vec<LuaValue> = args.into_iter().collect();
            let pos = cframe_from_args(&values)?;
            ud(lua, CFrameUd { pos })
        })?,
    )?;
    t.set(
        "identity",
        lua.create_function(|lua, ()| ud(lua, CFrameUd { pos: [0.0; 3] }))?,
    )?;
    g.set("CFrame", t)?;

    // UDim
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|lua, (scale, offset): (Option<f64>, Option<f64>)| {
            ud(
                lua,
                UDimUd {
                    scale: scale.unwrap_or(0.0) as f32,
                    offset: offset.unwrap_or(0.0) as f32,
                },
            )
        })?,
    )?;
    g.set("UDim", t)?;

    // UDim2
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(
            |lua,
             (xs, xo, ys, yo): (Option<f64>, Option<f64>, Option<f64>, Option<f64>)| {
                ud(
                    lua,
                    UDim2Ud {
                        x: UDimUd {
                            scale: xs.unwrap_or(0.0) as f32,
                            offset: xo.unwrap_or(0.0) as f32,
                        },
                        y: UDimUd {
                            scale: ys.unwrap_or(0.0) as f32,
                            offset: yo.unwrap_or(0.0) as f32,
                        },
                    },
                )
            },
        )?,
    )?;
    t.set(
        "fromScale",
        lua.create_function(|lua, (xs, ys): (f64, f64)| {
            ud(
                lua,
                UDim2Ud {
                    x: UDimUd {
                        scale: xs as f32,
                        offset: 0.0,
                    },
                    y: UDimUd {
                        scale: ys as f32,
                        offset: 0.0,
                    },
                },
            )
        })?,
    )?;
    t.set(
        "fromOffset",
        lua.create_function(|lua, (xo, yo): (f64, f64)| {
            ud(
                lua,
                UDim2Ud {
                    x: UDimUd {
                        scale: 0.0,
                        offset: xo as f32,
                    },
                    y: UDimUd {
                        scale: 0.0,
                        offset: yo as f32,
                    },
                },
            )
        })?,
    )?;
    g.set("UDim2", t)?;

    // BrickColor
    let t = lua.create_table()?;
    t.set(
        "new",
        lua.create_function(|lua, value: LuaValue| {
            let bc = match &value {
                LuaValue::String(s) => {
                    let name = s.to_string_lossy();
                    let lower = name.to_lowercase();
                    match BRICK_PALETTE
                        .iter()
                        .find(|(n, _, _)| n.to_lowercase() == lower)
                    {
                        Some((n, c, num)) => BrickColorUd {
                            name: n.to_string(),
                            color: *c,
                            number: *num,
                        },
                        None => BrickColorUd {
                            name,
                            color: [0.64, 0.64, 0.64],
                            number: 194,
                        },
                    }
                }
                LuaValue::Integer(_) | LuaValue::Number(_) => {
                    let n = value_as_f64(&value).unwrap_or(0.0) as i64;
                    let idx = (n.rem_euclid(BRICK_PALETTE.len() as i64)) as usize;
                    let (name, c, num) = BRICK_PALETTE[idx];
                    BrickColorUd {
                        name: format!("{} ({})", name, n),
                        color: c,
                        number: n,
                    }
                    .with_base_name(name, num)
                }
                LuaValue::UserData(u) => {
                    if let Ok(c) = u.borrow::<Color3Ud>() {
                        BrickColorUd {
                            name: "Custom".into(),
                            color: c.0,
                            number: 0,
                        }
                    } else if let Ok(b) = u.borrow::<BrickColorUd>() {
                        b.clone()
                    } else {
                        return Err(rt("BrickColor.new expects a string, number or Color3"));
                    }
                }
                _ => return Err(rt("BrickColor.new expects a string, number or Color3")),
            };
            ud(lua, bc)
        })?,
    )?;
    g.set("BrickColor", t)?;

    // Enum
    g.set("Enum", create_enum_table(lua)?)?;

    Ok(())
}

impl BrickColorUd {
    fn with_base_name(mut self, name: &str, canonical: i64) -> Self {
        // Numbered lookup uses the canonical palette entry's colour and number.
        self.name = name.to_string();
        self.number = canonical;
        self
    }
}
