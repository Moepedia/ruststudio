//! Converts rbx-core scene instances into renderable parts (oriented boxes).

use crate::math::{Mat3, Vec3};
use rbx_core::{InstanceId, Scene, Value};
use std::collections::BTreeMap;

/// A renderable oriented box extracted from a Part-like instance.
#[derive(Clone, Debug)]
pub struct RenderPart {
    pub id: InstanceId,
    pub name: String,
    pub center: Vec3,
    /// Half of the Size vector along the part's local axes.
    pub half_extents: Vec3,
    /// Local -> world rotation.
    pub rotation: Mat3,
    pub color: [f32; 3],
    pub transparency: f32,
}

impl RenderPart {
    /// Local point -> world point.
    pub fn local_to_world(&self, local: Vec3) -> Vec3 {
        self.center + self.rotation.mul_vec(local)
    }

    /// World-axis-aligned bounding box of the rotated box: (min, max).
    pub fn world_aabb(&self) -> (Vec3, Vec3) {
        let r = self.rotation;
        let ex = (r.m[0][0] * self.half_extents.x).abs()
            + (r.m[0][1] * self.half_extents.y).abs()
            + (r.m[0][2] * self.half_extents.z).abs();
        let ey = (r.m[1][0] * self.half_extents.x).abs()
            + (r.m[1][1] * self.half_extents.y).abs()
            + (r.m[1][2] * self.half_extents.z).abs();
        let ez = (r.m[2][0] * self.half_extents.x).abs()
            + (r.m[2][1] * self.half_extents.y).abs()
            + (r.m[2][2] * self.half_extents.z).abs();
        let e = Vec3::new(ex, ey, ez);
        (self.center - e, self.center + e)
    }

    /// The 8 world-space corners of the box.
    pub fn corners(&self) -> [Vec3; 8] {
        let mut out = [Vec3::ZERO; 8];
        let h = self.half_extents;
        let signs = [
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ];
        for (i, s) in signs.iter().enumerate() {
            out[i] = self.local_to_world(Vec3::new(s[0] * h.x, s[1] * h.y, s[2] * h.z));
        }
        out
    }
}

pub fn is_part_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Part"
            | "WedgePart"
            | "CornerWedgePart"
            | "MeshPart"
            | "SpawnLocation"
            | "Seat"
            | "VehicleSeat"
            | "TrussPart"
            | "UnionOperation"
            | "PartOperation"
            | "FlagStand"
            | "Platform"
    )
}

fn as_vec3(v: &Value) -> Option<Vec3> {
    match v {
        Value::Vector3(a) => Some(Vec3::from_array(*a)),
        Value::Vector2(a) => Some(Vec3::new(a[0], a[1], 0.0)),
        _ => None,
    }
}

fn as_f32(v: &Value) -> Option<f32> {
    match v {
        Value::Number(n) => Some(*n as f32),
        _ => None,
    }
}

fn find_vec3_key(props: &BTreeMap<String, Value>, keys: &[&str]) -> Option<Vec3> {
    for k in keys {
        if let Some(v) = props.get(*k) {
            if let Some(p) = as_vec3(v) {
                return Some(p);
            }
        }
    }
    None
}

fn position_from_props(props: &BTreeMap<String, Value>) -> Vec3 {
    if let Some(p) = find_vec3_key(props, &["Position", "position", "Pos"]) {
        return p;
    }
    for key in ["CFrame", "cframe"] {
        let Some(v) = props.get(key) else { continue };
        match v {
            Value::Map(m) => {
                if let Some(p) = find_vec3_key(m, &["Position", "position", "Pos", "p"]) {
                    return p;
                }
                let x = m.get("X").and_then(as_f32);
                let y = m.get("Y").and_then(as_f32);
                let z = m.get("Z").and_then(as_f32);
                if x.is_some() || y.is_some() || z.is_some() {
                    return Vec3::new(x.unwrap_or(0.0), y.unwrap_or(0.0), z.unwrap_or(0.0));
                }
            }
            Value::Vector3(a) => return Vec3::from_array(*a),
            _ => {}
        }
    }
    Vec3::ZERO
}

fn matrix_from_value(v: &Value) -> Option<Mat3> {
    match v {
        Value::Array(items) => {
            let nums: Vec<f32> = items
                .iter()
                .filter_map(|x| match x {
                    Value::Number(n) => Some(*n as f32),
                    _ => None,
                })
                .collect();
            if nums.len() >= 9 {
                let mut a = [0.0f32; 9];
                a.copy_from_slice(&nums[..9]);
                return Some(Mat3::from_array(a));
            }
            None
        }
        Value::Map(m) => {
            // Accept either {"R00":..,"R01":..} or nested rows {"0": [..], ...}.
            let names = [
                ["R00", "R01", "R02"],
                ["R10", "R11", "R12"],
                ["R20", "R21", "R22"],
            ];
            let mut a = [0.0f32; 9];
            let mut ok = true;
            for (r, row) in names.iter().enumerate() {
                for (c, name) in row.iter().enumerate() {
                    match m.get(*name).and_then(as_f32) {
                        Some(x) => a[r * 3 + c] = x,
                        None => {
                            ok = false;
                        }
                    }
                }
            }
            if ok {
                Some(Mat3::from_array(a))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn rotation_from_props(props: &BTreeMap<String, Value>) -> Mat3 {
    // CFrame rotation matrix / angles take precedence if present.
    for key in ["CFrame", "cframe"] {
        if let Some(Value::Map(m)) = props.get(key) {
            if let Some(r) = m.get("Rotation").and_then(matrix_from_value) {
                return r;
            }
            if let Some(r) = m.get("Matrix").and_then(matrix_from_value) {
                return r;
            }
            if let Some(angles) = find_vec3_key(m, &["Angles", "Orientation", "Euler"]) {
                return Mat3::from_euler_yxz_deg(angles.x, angles.y, angles.z);
            }
            // Roblox CFrame maps may carry R00..R22 directly.
            let mut a = [0.0f32; 9];
            let names = [
                ["R00", "R01", "R02"],
                ["R10", "R11", "R12"],
                ["R20", "R21", "R22"],
            ];
            let mut ok = true;
            for (r, row) in names.iter().enumerate() {
                for (c, name) in row.iter().enumerate() {
                    match m.get(*name).and_then(as_f32) {
                        Some(x) => a[r * 3 + c] = x,
                        None => ok = false,
                    }
                }
            }
            if ok {
                return Mat3::from_array(a);
            }
        }
    }
    if let Some(o) = find_vec3_key(props, &["Orientation", "orientation", "Rotation", "rotation"]) {
        return Mat3::from_euler_yxz_deg(o.x, o.y, o.z);
    }
    Mat3::identity()
}

fn color_from_props(props: &BTreeMap<String, Value>) -> [f32; 3] {
    const DEFAULT: [f32; 3] = [0.639, 0.635, 0.647]; // Roblox Medium stone grey
    let clamp01 = |c: [f32; 3]| [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0)];
    // "Color" is the canonical property written by rbx-core defaults / XML import;
    // "Color3uint8" and "Color3" are accepted aliases.
    for key in ["Color", "Color3uint8", "Color3"] {
        let Some(v) = props.get(key) else { continue };
        match v {
            Value::Color3(c) => return clamp01(*c),
            Value::Vector3(c) => {
                // Color3uint8 / legacy Color are stored as 0..255 byte triples.
                if key == "Color3uint8" || key == "Color" || c.iter().any(|x| *x > 1.0) {
                    return clamp01([c[0] / 255.0, c[1] / 255.0, c[2] / 255.0]);
                }
                return clamp01(*c);
            }
            _ => {}
        }
    }
    DEFAULT
}

/// Build a `RenderPart` from an instance, if it is a renderable Part-like class.
pub fn part_from_instance(scene: &Scene, id: InstanceId) -> Option<RenderPart> {
    let inst = scene.get(id)?;
    if !inst.enabled || !is_part_class(&inst.class_name) {
        return None;
    }
    let props = &inst.properties;
    let size = find_vec3_key(props, &["Size", "size"]).unwrap_or(Vec3::new(4.0, 1.0, 2.0));
    let half_extents = Vec3::new(size.x.abs() * 0.5, size.y.abs() * 0.5, size.z.abs() * 0.5);
    let transparency = props.get("Transparency").and_then(as_f32).unwrap_or(0.0);
    if transparency >= 0.99 {
        return None;
    }
    Some(RenderPart {
        id,
        name: inst.name.clone(),
        center: position_from_props(props),
        half_extents,
        rotation: rotation_from_props(props),
        color: color_from_props(props),
        transparency: transparency.clamp(0.0, 1.0),
    })
}

/// Extract all renderable parts from the scene, sorted by instance id for determinism.
pub fn extract_parts(scene: &Scene) -> Vec<RenderPart> {
    let mut ids: Vec<InstanceId> = scene.instances.keys().copied().collect();
    ids.sort_unstable();
    ids.into_iter().filter_map(|id| part_from_instance(scene, id)).collect()
}

/// World-space point at the center of a part (defaults to origin if missing).
pub fn part_center(scene: &Scene, id: InstanceId) -> Option<Vec3> {
    part_from_instance(scene, id).map(|p| p.center)
}
