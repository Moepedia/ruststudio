//! Lightweight Roblox-compatible datatypes and conversions to/from [`Value`].

use std::collections::BTreeMap;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use serde::{Deserialize, Serialize};

use crate::value::Value;

// ---------------------------------------------------------------------------
// Vector2
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub const ZERO: Vector2 = Vector2 { x: 0.0, y: 0.0 };
    pub const ONE: Vector2 = Vector2 { x: 1.0, y: 1.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub const fn from_array(a: [f32; 2]) -> Self {
        Self { x: a[0], y: a[1] }
    }
    pub const fn to_array(self) -> [f32; 2] {
        [self.x, self.y]
    }
    pub fn magnitude(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn dot(self, other: Vector2) -> f32 {
        self.x * other.x + self.y * other.y
    }
    pub fn lerp(self, other: Vector2, t: f32) -> Vector2 {
        self + (other - self) * t
    }
}

impl Add for Vector2 {
    type Output = Vector2;
    fn add(self, o: Vector2) -> Vector2 {
        Vector2::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Vector2 {
    type Output = Vector2;
    fn sub(self, o: Vector2) -> Vector2 {
        Vector2::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Vector2 {
    type Output = Vector2;
    fn mul(self, s: f32) -> Vector2 {
        Vector2::new(self.x * s, self.y * s)
    }
}

// ---------------------------------------------------------------------------
// Vector3
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const ZERO: Vector3 = Vector3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Vector3 = Vector3 { x: 1.0, y: 1.0, z: 1.0 };
    pub const X: Vector3 = Vector3 { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Vector3 = Vector3 { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Vector3 = Vector3 { x: 0.0, y: 0.0, z: 1.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub const fn from_array(a: [f32; 3]) -> Self {
        Self { x: a[0], y: a[1], z: a[2] }
    }
    pub const fn from_array_f64(a: [f64; 3]) -> Self {
        Self { x: a[0] as f32, y: a[1] as f32, z: a[2] as f32 }
    }
    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
    pub fn dot(self, other: Vector3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    pub fn cross(self, other: Vector3) -> Vector3 {
        Vector3::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }
    pub fn magnitude(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn magnitude_squared(self) -> f32 {
        self.dot(self)
    }
    pub fn normalized(self) -> Vector3 {
        let m = self.magnitude();
        if m > 1e-12 {
            self / m
        } else {
            Vector3::ZERO
        }
    }
    pub fn lerp(self, other: Vector3, t: f32) -> Vector3 {
        self + (other - self) * t
    }
    pub fn abs(self) -> Vector3 {
        Vector3::new(self.x.abs(), self.y.abs(), self.z.abs())
    }
    pub fn min(self, other: Vector3) -> Vector3 {
        Vector3::new(self.x.min(other.x), self.y.min(other.y), self.z.min(other.z))
    }
    pub fn max(self, other: Vector3) -> Vector3 {
        Vector3::new(self.x.max(other.x), self.y.max(other.y), self.z.max(other.z))
    }
}

impl Add for Vector3 {
    type Output = Vector3;
    fn add(self, o: Vector3) -> Vector3 {
        Vector3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for Vector3 {
    fn add_assign(&mut self, o: Vector3) {
        *self = *self + o;
    }
}
impl Sub for Vector3 {
    type Output = Vector3;
    fn sub(self, o: Vector3) -> Vector3 {
        Vector3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl SubAssign for Vector3 {
    fn sub_assign(&mut self, o: Vector3) {
        *self = *self - o;
    }
}
impl Mul<f32> for Vector3 {
    type Output = Vector3;
    fn mul(self, s: f32) -> Vector3 {
        Vector3::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Mul<Vector3> for Vector3 {
    type Output = Vector3;
    fn mul(self, o: Vector3) -> Vector3 {
        Vector3::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Div<f32> for Vector3 {
    type Output = Vector3;
    fn div(self, s: f32) -> Vector3 {
        Vector3::new(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for Vector3 {
    type Output = Vector3;
    fn neg(self) -> Vector3 {
        Vector3::new(-self.x, -self.y, -self.z)
    }
}

// ---------------------------------------------------------------------------
// Color3
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color3 {
    pub const WHITE: Color3 = Color3 { r: 1.0, g: 1.0, b: 1.0 };
    pub const BLACK: Color3 = Color3 { r: 0.0, g: 0.0, b: 0.0 };

    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }
    pub const fn from_array(a: [f32; 3]) -> Self {
        Self { r: a[0], g: a[1], b: a[2] }
    }
    pub const fn to_array(self) -> [f32; 3] {
        [self.r, self.g, self.b]
    }
    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Color3::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    }
    pub fn to_rgb8(self) -> [u8; 3] {
        [
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        ]
    }
    pub fn from_u32(v: u32) -> Self {
        Color3::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }
    pub fn to_u32(self) -> u32 {
        let [r, g, b] = self.to_rgb8();
        ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
    }
    pub fn lerp(self, other: Color3, t: f32) -> Color3 {
        Color3::new(
            self.r + (other.r - self.r) * t,
            self.g + (other.g - self.g) * t,
            self.b + (other.b - self.b) * t,
        )
    }
}

// ---------------------------------------------------------------------------
// UDim / UDim2
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UDim {
    pub scale: f32,
    pub offset: i32,
}

impl UDim {
    pub const fn new(scale: f32, offset: i32) -> Self {
        Self { scale, offset }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UDim2 {
    pub x: UDim,
    pub y: UDim,
}

impl UDim2 {
    pub const fn new(x_scale: f32, x_offset: i32, y_scale: f32, y_offset: i32) -> Self {
        Self {
            x: UDim::new(x_scale, x_offset),
            y: UDim::new(y_scale, y_offset),
        }
    }
    pub const fn from_scale(sx: f32, sy: f32) -> Self {
        Self::new(sx, 0, sy, 0)
    }
    pub const fn from_offset(x: i32, y: i32) -> Self {
        Self::new(0.0, x, 0.0, y)
    }
    /// Resolve against a parent pixel size.
    pub fn to_pixels(self, parent: Vector2) -> Vector2 {
        Vector2::new(
            self.x.scale * parent.x + self.x.offset as f32,
            self.y.scale * parent.y + self.y.offset as f32,
        )
    }
}

// ---------------------------------------------------------------------------
// CFrame
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CFrame {
    pub position: Vector3,
    /// Row-major 3x3 rotation matrix.
    pub rotation: [f32; 9],
}

impl Default for CFrame {
    fn default() -> Self {
        CFrame::identity()
    }
}

impl CFrame {
    pub const fn identity() -> Self {
        Self {
            position: Vector3::ZERO,
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub const fn new(position: Vector3) -> Self {
        Self { position, rotation: CFrame::identity().rotation }
    }

    pub const fn from_position(x: f32, y: f32, z: f32) -> Self {
        Self::new(Vector3::new(x, y, z))
    }

    pub fn from_rotation(position: Vector3, rotation: [f32; 9]) -> Self {
        Self { position, rotation }
    }

    /// Rotation from Euler angles in radians, using Roblox's YXZ order
    /// (yaw around Y, then pitch around X, then roll around Z).
    pub fn from_euler(position: Vector3, rx: f32, ry: f32, rz: f32) -> Self {
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        let (sz, cz) = rz.sin_cos();
        // R = Ry * Rx * Rz
        let r00 = cy * cz + sy * sx * sz;
        let r01 = -cy * sz + sy * sx * cz;
        let r02 = sy * cx;
        let r10 = cx * sz;
        let r11 = cx * cz;
        let r12 = -sx;
        let r20 = -sy * cz + cy * sx * sz;
        let r21 = sy * sz + cy * sx * cz;
        let r22 = cy * cx;
        Self {
            position,
            rotation: [r00, r01, r02, r10, r11, r12, r20, r21, r22],
        }
    }

    /// Build a CFrame at `position` looking toward `target` with world up.
    pub fn look_at(position: Vector3, target: Vector3) -> Self {
        let dir = (target - position).normalized();
        let up = if dir.y.abs() > 0.999 {
            Vector3::Z
        } else {
            Vector3::Y
        };
        let right = dir.cross(up).normalized();
        let new_up = right.cross(dir);
        // Columns: right, up, -dir (Roblox camera looks down -Z).
        let back = -dir;
        let rotation = [
            right.x, new_up.x, back.x,
            right.y, new_up.y, back.y,
            right.z, new_up.z, back.z,
        ];
        Self { position, rotation }
    }

    pub fn right_vector(&self) -> Vector3 {
        Vector3::new(self.rotation[0], self.rotation[3], self.rotation[6])
    }
    pub fn up_vector(&self) -> Vector3 {
        Vector3::new(self.rotation[1], self.rotation[4], self.rotation[7])
    }
    pub fn look_vector(&self) -> Vector3 {
        Vector3::new(-self.rotation[2], -self.rotation[5], -self.rotation[8])
    }

    /// Transform a point from this CFrame's local space to world space.
    pub fn point_to_world(&self, p: Vector3) -> Vector3 {
        let r = &self.rotation;
        Vector3::new(
            r[0] * p.x + r[1] * p.y + r[2] * p.z + self.position.x,
            r[3] * p.x + r[4] * p.y + r[5] * p.z + self.position.y,
            r[6] * p.x + r[7] * p.y + r[8] * p.z + self.position.z,
        )
    }

    pub fn vector_to_world(&self, v: Vector3) -> Vector3 {
        let r = &self.rotation;
        Vector3::new(
            r[0] * v.x + r[1] * v.y + r[2] * v.z,
            r[3] * v.x + r[4] * v.y + r[5] * v.z,
            r[6] * v.x + r[7] * v.y + r[8] * v.z,
        )
    }

    pub fn inverse(&self) -> CFrame {
        let r = self.rotation;
        let rt = [r[0], r[3], r[6], r[1], r[4], r[7], r[2], r[5], r[8]];
        let inv_pos = -CFrame { position: Vector3::ZERO, rotation: rt }.vector_to_world(self.position);
        CFrame { position: inv_pos, rotation: rt }
    }

    pub fn to_object_space(&self, p: Vector3) -> Vector3 {
        self.inverse().point_to_world(p)
    }
}

impl Mul for CFrame {
    type Output = CFrame;
    fn mul(self, other: CFrame) -> CFrame {
        let a = self.rotation;
        let b = other.rotation;
        let mut r = [0.0f32; 9];
        for row in 0..3 {
            for col in 0..3 {
                r[row * 3 + col] = a[row * 3] * b[col]
                    + a[row * 3 + 1] * b[3 + col]
                    + a[row * 3 + 2] * b[6 + col];
            }
        }
        CFrame {
            position: self.point_to_world(other.position),
            rotation: r,
        }
    }
}

impl Mul<Vector3> for CFrame {
    type Output = Vector3;
    fn mul(self, v: Vector3) -> Vector3 {
        self.point_to_world(v)
    }
}

// ---------------------------------------------------------------------------
// BrickColor
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u16)]
pub enum BrickColor {
    White = 1,
    Grey = 194,
    DarkGrey = 199,
    Black = 26,
    Red = 1004,
    BrightRed = 21,
    Green = 1020,
    BrightGreen = 37,
    Blue = 1010,
    BrightBlue = 23,
    Yellow = 1006,
    BrightYellow = 24,
    Orange = 1060,
    Brown = 192,
}

impl BrickColor {
    /// The nearest Clay/Roblox-ish RGB for a brick color number.
    pub fn from_number(n: u16) -> BrickColor {
        match n {
            1 => BrickColor::White,
            199 => BrickColor::DarkGrey,
            26 => BrickColor::Black,
            1004 => BrickColor::Red,
            21 => BrickColor::BrightRed,
            1020 => BrickColor::Green,
            37 => BrickColor::BrightGreen,
            1010 => BrickColor::Blue,
            23 => BrickColor::BrightBlue,
            1006 => BrickColor::Yellow,
            24 => BrickColor::BrightYellow,
            1060 => BrickColor::Orange,
            192 => BrickColor::Brown,
            _ => BrickColor::Grey,
        }
    }

    pub fn number(self) -> u16 {
        self as u16
    }

    pub fn to_color3(self) -> Color3 {
        match self {
            BrickColor::White => Color3::new(0.949, 0.953, 0.953),
            BrickColor::Grey => Color3::new(0.639, 0.635, 0.647),
            BrickColor::DarkGrey => Color3::new(0.388, 0.373, 0.384),
            BrickColor::Black => Color3::new(0.106, 0.165, 0.173),
            BrickColor::Red => Color3::new(0.769, 0.157, 0.110),
            BrickColor::BrightRed => Color3::new(0.768, 0.156, 0.109),
            BrickColor::Green => Color3::new(0.288, 0.471, 0.210),
            BrickColor::BrightGreen => Color3::new(0.290, 0.729, 0.145),
            BrickColor::Blue => Color3::new(0.050, 0.411, 0.674),
            BrickColor::BrightBlue => Color3::new(0.050, 0.411, 0.674),
            BrickColor::Yellow => Color3::new(0.960, 0.784, 0.266),
            BrickColor::BrightYellow => Color3::new(0.960, 0.784, 0.266),
            BrickColor::Orange => Color3::new(0.854, 0.517, 0.192),
            BrickColor::Brown => Color3::new(0.415, 0.258, 0.156),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BrickColor::White => "Institutional white",
            BrickColor::Grey => "Medium stone grey",
            BrickColor::DarkGrey => "Dark stone grey",
            BrickColor::Black => "Really black",
            BrickColor::Red | BrickColor::BrightRed => "Bright red",
            BrickColor::Green => "Dark green",
            BrickColor::BrightGreen => "Lime green",
            BrickColor::Blue | BrickColor::BrightBlue => "Bright blue",
            BrickColor::Yellow | BrickColor::BrightYellow => "New Yeller",
            BrickColor::Orange => "Bright orange",
            BrickColor::Brown => "Earth brown",
        }
    }
}

// ---------------------------------------------------------------------------
// Value conversions
// ---------------------------------------------------------------------------

fn map_of(pairs: &[(&str, f32)]) -> Value {
    let mut m = BTreeMap::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), Value::Number(*v as f64));
    }
    Value::Map(m)
}

fn map_f64_of(pairs: &[(&str, f64)]) -> Value {
    let mut m = BTreeMap::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), Value::Number(*v));
    }
    Value::Map(m)
}

fn get_f64(m: &BTreeMap<String, Value>, key: &str) -> Option<f64> {
    m.get(key).and_then(|v| v.as_f64())
}

fn get_f32(m: &BTreeMap<String, Value>, key: &str, default: f32) -> f32 {
    get_f64(m, key).map(|v| v as f32).unwrap_or(default)
}

pub fn vector3_to_value(v: Vector3) -> Value {
    Value::Vector3(v.to_array())
}
pub fn vector3_from_value(v: &Value) -> Option<Vector3> {
    v.as_vector3().map(Vector3::from_array)
}
pub fn vector2_from_value(v: &Value) -> Option<Vector2> {
    v.as_vector2().map(Vector2::from_array)
}
pub fn color3_from_value(v: &Value) -> Option<Color3> {
    v.as_color3().map(Color3::from_array)
}
pub fn color3_to_value(c: Color3) -> Value {
    Value::Color3(c.to_array())
}

pub fn cframe_to_value(cf: CFrame) -> Value {
    let r = cf.rotation;
    map_f64_of(&[
        ("X", cf.position.x as f64),
        ("Y", cf.position.y as f64),
        ("Z", cf.position.z as f64),
        ("R00", r[0] as f64),
        ("R01", r[1] as f64),
        ("R02", r[2] as f64),
        ("R10", r[3] as f64),
        ("R11", r[4] as f64),
        ("R12", r[5] as f64),
        ("R20", r[6] as f64),
        ("R21", r[7] as f64),
        ("R22", r[8] as f64),
    ])
}

pub fn cframe_from_value(v: &Value) -> Option<CFrame> {
    let m = v.as_map()?;
    let x = get_f64(m, "X")? as f32;
    let y = get_f64(m, "Y")? as f32;
    let z = get_f64(m, "Z")? as f32;
    let rotation = if get_f64(m, "R00").is_some() {
        [
            get_f32(m, "R00", 1.0),
            get_f32(m, "R01", 0.0),
            get_f32(m, "R02", 0.0),
            get_f32(m, "R10", 0.0),
            get_f32(m, "R11", 1.0),
            get_f32(m, "R12", 0.0),
            get_f32(m, "R20", 0.0),
            get_f32(m, "R21", 0.0),
            get_f32(m, "R22", 1.0),
        ]
    } else {
        CFrame::identity().rotation
    };
    Some(CFrame {
        position: Vector3::new(x, y, z),
        rotation,
    })
}

pub fn udim2_to_value(u: UDim2) -> Value {
    map_of(&[
        ("XScale", u.x.scale),
        ("XOffset", u.x.offset as f32),
        ("YScale", u.y.scale),
        ("YOffset", u.y.offset as f32),
    ])
}

pub fn udim2_from_value(v: &Value) -> Option<UDim2> {
    let m = v.as_map()?;
    Some(UDim2::new(
        get_f32(m, "XScale", 0.0),
        get_f64(m, "XOffset").unwrap_or(0.0) as i32,
        get_f32(m, "YScale", 0.0),
        get_f64(m, "YOffset").unwrap_or(0.0) as i32,
    ))
}
