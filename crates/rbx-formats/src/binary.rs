//! Roblox binary place/model (`.rbxl` / `.rbxm`) parser and detector.
//!
//! # Supported
//! * Magic/header detection (32-byte header, version 0 layout).
//! * Chunk framing: `META`, `SSTR`, `INST`, `PROP`, `PRNT`, `END`, with LZ4
//!   block decompression (`lz4_flex`) when `compressed_size > 0` (raw when 0).
//! * Metadata pairs, shared-string table (MD5 + length + bytes entries).
//! * Simple INST/PROP/PRNT decoding into a [`Scene`]: referents are read as
//!   plain little-endian `i32`s, properties are decoded for the common type
//!   ids (string, bool, int32, float32/64, UDim, UDim2, BrickColor, Color3,
//!   Vector2/3, CFrame, Enum, Ref, NumberRange, NumberSequence,
//!   ColorSequence, Rect, Int64, SharedString, ProtectedString).
//!
//! # Known limitations
//! * Modern Roblox files using byte-interleaved/varint referent encoding,
//!   `object_format` extensions beyond the per-instance service marker, or
//!   non-LZ4 compression (e.g. zstd) are rejected with a structured
//!   [`FormatError`] instead of silently producing wrong data.
//! * Unsupported chunk names return [`FormatError::UnsupportedChunk`].
//! * Unsupported property type ids return [`FormatError::UnsupportedProperty`].

use std::collections::{BTreeMap, HashMap};

use rbx_core::{cframe_to_value, CFrame, Color3, InstanceId, Scene, Value};

use crate::error::FormatError;

pub const BINARY_MAGIC: &[u8; 14] = b"<roblox!\x89\xff\x0d\x0a\x1a\x0a";

struct Writer {
    data: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Writer { data: Vec::new() }
    }

    fn u8(&mut self, v: u8) {
        self.data.push(v);
    }

    fn bool(&mut self, v: bool) {
        self.data.push(if v { 1 } else { 0 });
    }

    fn u16(&mut self, v: u16) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn i32(&mut self, v: i32) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn i64(&mut self, v: i64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn i16(&mut self, v: i16) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn f32(&mut self, v: f32) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn f64(&mut self, v: f64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn string(&mut self, s: &str) {
        let bytes = s.as_bytes();
        self.u32(bytes.len() as u32);
        self.data.extend_from_slice(bytes);
    }

    fn bytes(&mut self, b: &[u8]) {
        self.u32(b.len() as u32);
        self.data.extend_from_slice(b);
    }

    fn finish(self) -> Vec<u8> {
        self.data
    }
}

#[derive(Clone, Debug)]
pub struct BinaryChunk {
    pub name: [u8; 4],
    pub compressed_size: u32,
    pub uncompressed_size: u32,
    pub data: Vec<u8>,
}

impl BinaryChunk {
    pub fn name_str(&self) -> String {
        String::from_utf8_lossy(&self.name).to_string()
    }
}

#[derive(Clone, Debug)]
pub struct BinaryFile {
    pub num_classes: u32,
    pub num_instances: u32,
    pub chunks: Vec<BinaryChunk>,
    pub metadata: HashMap<String, String>,
    pub shared_strings: Vec<Vec<u8>>,
}

/// Detect if raw bytes are Roblox binary format, Roblox XML format, or unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat {
    Binary,
    Xml,
    Unknown,
}

pub fn detect_format(bytes: &[u8]) -> FileFormat {
    if bytes.len() >= 14 && &bytes[0..14] == BINARY_MAGIC {
        FileFormat::Binary
    } else {
        let s = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
        let s = s.trim_start_matches('\u{feff}').trim_start();
        if s.starts_with("<roblox") || s.starts_with("<?xml") {
            FileFormat::Xml
        } else {
            FileFormat::Unknown
        }
    }
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], FormatError> {
        if self.pos + n > self.data.len() {
            return Err(FormatError::Binary(format!(
                "unexpected EOF at offset {} (needed {} bytes)",
                self.pos, n
            )));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, FormatError> {
        Ok(self.take(1)?[0])
    }
    fn bool(&mut self) -> Result<bool, FormatError> {
        Ok(self.u8()? != 0)
    }
    fn u16(&mut self) -> Result<u16, FormatError> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, FormatError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32, FormatError> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i64(&mut self) -> Result<i64, FormatError> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn i16(&mut self) -> Result<i16, FormatError> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f32, FormatError> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f64(&mut self) -> Result<f64, FormatError> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn string(&mut self) -> Result<String, FormatError> {
        let len = self.u32()? as usize;
        let bytes = self.take(len)?;
        Ok(String::from_utf8_lossy(bytes).to_string())
    }
    fn bytes(&mut self) -> Result<Vec<u8>, FormatError> {
        let len = self.u32()? as usize;
        Ok(self.take(len)?.to_vec())
    }
}

fn vec2(c: &mut Cursor) -> Result<Value, FormatError> {
    Ok(Value::Vector2([c.f32()?, c.f32()?]))
}
fn vec3(c: &mut Cursor) -> Result<Value, FormatError> {
    Ok(Value::Vector3([c.f32()?, c.f32()?, c.f32()?]))
}
fn color3(c: &mut Cursor) -> Result<Value, FormatError> {
    Ok(Value::Color3([c.f32()?, c.f32()?, c.f32()?]))
}
fn cframe(c: &mut Cursor) -> Result<Value, FormatError> {
    let x = c.f32()?;
    let y = c.f32()?;
    let z = c.f32()?;
    let mut r = [0.0f32; 9];
    for v in &mut r {
        *v = c.f32()?;
    }
    Ok(cframe_to_value(CFrame::from_rotation(
        rbx_core::Vector3::new(x, y, z),
        r,
    )))
}

/// Decode a single property value of binary `type_id`.
fn decode_value(c: &mut Cursor, type_id: u8, shared_strings: &[Vec<u8>]) -> Result<Value, FormatError> {
    match type_id {
        0x01 => Ok(Value::String(c.string()?)),
        0x02 => Ok(Value::Bool(c.bool()?)),
        0x03 => Ok(Value::Number(c.i32()? as f64)),
        0x04 => Ok(Value::Number(c.f32()? as f64)),
        0x05 => Ok(Value::Number(c.f64()?)),
        0x06 => {
            // UDim: scale f32, offset i32
            let mut m = BTreeMap::new();
            m.insert("Scale".to_string(), Value::Number(c.f32()? as f64));
            m.insert("Offset".to_string(), Value::Number(c.i32()? as f64));
            Ok(Value::Map(m))
        }
        0x07 => {
            // UDim2: XS f32, XO i32, YS f32, YO i32
            let xs = c.f32()?;
            let xo = c.i32()?;
            let ys = c.f32()?;
            let yo = c.i32()?;
            let mut m = BTreeMap::new();
            m.insert("XScale".to_string(), Value::Number(xs as f64));
            m.insert("XOffset".to_string(), Value::Number(xo as f64));
            m.insert("YScale".to_string(), Value::Number(ys as f64));
            m.insert("YOffset".to_string(), Value::Number(yo as f64));
            Ok(Value::Map(m))
        }
        0x08 => {
            // Ray: origin Vector3 + direction Vector3 -> map
            let ox = c.f32()?;
            let oy = c.f32()?;
            let oz = c.f32()?;
            let dx = c.f32()?;
            let dy = c.f32()?;
            let dz = c.f32()?;
            let mut m = BTreeMap::new();
            m.insert(
                "Origin".to_string(),
                Value::Vector3([ox, oy, oz]),
            );
            m.insert(
                "Direction".to_string(),
                Value::Vector3([dx, dy, dz]),
            );
            Ok(Value::Map(m))
        }
        0x09 | 0x0A => Ok(Value::Number(c.u8()? as f64)),
        0x0B => Ok(Value::Number(c.u32()? as f64)),
        0x0C => color3(c),
        0x0D => vec2(c),
        0x0E => vec3(c),
        0x0F => cframe(c),
        0x10 => {
            let x = c.f32()?;
            let y = c.f32()?;
            let z = c.f32()?;
            let w = c.f32()?;
            let mut m = BTreeMap::new();
            for (k, v) in [("X", x), ("Y", y), ("Z", z), ("W", w)] {
                m.insert(k.to_string(), Value::Number(v as f64));
            }
            Ok(Value::Map(m))
        }
        0x11 => Ok(Value::Number(c.u32()? as f64)),
        0x12 => {
            let r = c.i32()?;
            if r < 0 {
                Ok(Value::Nil)
            } else {
                Ok(Value::String(format!("\u{1}BREF:{r}")))
            }
        }
        0x13 => {
            let x = c.i16()?;
            let y = c.i16()?;
            let z = c.i16()?;
            Ok(Value::Vector3([x as f32, y as f32, z as f32]))
        }
        0x14 => {
            // NumberSequence: u32 count, then (time f32, value f32, envelope f32)
            let count = c.u32()? as usize;
            let mut arr = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                let t = c.f32()?;
                let v = c.f32()?;
                let e = c.f32()?;
                let mut m = BTreeMap::new();
                m.insert("Time".to_string(), Value::Number(t as f64));
                m.insert("Value".to_string(), Value::Number(v as f64));
                m.insert("Envelope".to_string(), Value::Number(e as f64));
                arr.push(Value::Map(m));
            }
            Ok(Value::Array(arr))
        }
        0x15 => {
            // ColorSequence: u32 count, then (time f32, Color3, envelope f32)
            let count = c.u32()? as usize;
            let mut arr = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                let t = c.f32()?;
                let col = color3(c)?;
                let e = c.f32()?;
                let mut m = BTreeMap::new();
                m.insert("Time".to_string(), Value::Number(t as f64));
                m.insert("Value".to_string(), col);
                m.insert("Envelope".to_string(), Value::Number(e as f64));
                arr.push(Value::Map(m));
            }
            Ok(Value::Array(arr))
        }
        0x16 => {
            let mut m = BTreeMap::new();
            m.insert("Min".to_string(), Value::Number(c.f32()? as f64));
            m.insert("Max".to_string(), Value::Number(c.f32()? as f64));
            Ok(Value::Map(m))
        }
        0x17 => {
            // Rect: minx, miny, maxx, maxy
            let mut m = BTreeMap::new();
            m.insert("MinX".to_string(), Value::Number(c.f32()? as f64));
            m.insert("MinY".to_string(), Value::Number(c.f32()? as f64));
            m.insert("MaxX".to_string(), Value::Number(c.f32()? as f64));
            m.insert("MaxY".to_string(), Value::Number(c.f32()? as f64));
            Ok(Value::Map(m))
        }
        0x18 => {
            // PhysicalProperties: 5 f32
            let mut m = BTreeMap::new();
            for k in [
                "Density",
                "Friction",
                "Elasticity",
                "FrictionWeight",
                "ElasticityWeight",
            ] {
                m.insert(k.to_string(), Value::Number(c.f32()? as f64));
            }
            Ok(Value::Map(m))
        }
        0x19 => {
            // Color3uint8: 4 bytes (RGBA); RGB used.
            let r = c.u8()?;
            let g = c.u8()?;
            let b = c.u8()?;
            let _a = c.u8()?;
            Ok(Value::Color3(Color3::from_rgb8(r, g, b).to_array()))
        }
        0x1A => Ok(Value::Number(c.i64()? as f64)),
        0x1B => {
            // SharedString: index into SSTR table (u32).
            let idx = c.u32()? as usize;
            match shared_strings.get(idx) {
                Some(bytes) => Ok(Value::String(String::from_utf8_lossy(bytes).to_string())),
                None => Err(FormatError::Binary(format!(
                    "shared string index {idx} out of range"
                ))),
            }
        }
        0x1C => Ok(Value::String(c.string()?)),
        0x1D => {
            // TerrainGrid: u32 length + bytes
            let len = c.u32()? as usize;
            let bytes = c.take(len)?.to_vec();
            Ok(Value::Bytes(bytes))
        }
        other => Err(FormatError::UnsupportedProperty {
            class_name: String::new(),
            property: String::new(),
            type_id: other,
        }),
    }
}

/// Parse raw binary byte slice into a structured [`BinaryFile`].
pub fn parse_binary_file(bytes: &[u8]) -> Result<BinaryFile, FormatError> {
    if bytes.len() < 32 {
        return Err(FormatError::Binary(
            "file too short for Roblox binary header".into(),
        ));
    }
    if &bytes[0..14] != BINARY_MAGIC {
        return Err(FormatError::Binary(
            "invalid Roblox binary magic header".into(),
        ));
    }

    let mut c = Cursor::new(&bytes[14..]);
    let _version = c.u16()?;
    let num_classes = c.u32()?;
    let num_instances = c.u32()?;
    let _reserved1 = c.u32()?;
    let _reserved2 = c.u32()?;

    let mut chunks = Vec::new();
    let mut metadata = HashMap::new();
    let mut shared_strings = Vec::new();

    while c.remaining() > 0 {
        if c.remaining() < 16 {
            return Err(FormatError::Binary(format!(
                "trailing {} bytes after last chunk",
                c.remaining()
            )));
        }
        let name_bytes = c.take(4)?;
        let mut chunk_name = [0u8; 4];
        chunk_name.copy_from_slice(name_bytes);
        let compressed_size = c.u32()?;
        let uncompressed_size = c.u32()?;
        let _chunk_reserved = c.u32()?;

        let payload_len = if compressed_size > 0 {
            compressed_size as usize
        } else {
            uncompressed_size as usize
        };
        let raw_payload = c.take(payload_len)?;
        let need_decompress = compressed_size > 0 && compressed_size != uncompressed_size;
        let data = if need_decompress {
            lz4_flex::decompress(raw_payload, uncompressed_size as usize).map_err(|e| {
                FormatError::Binary(format!(
                    "LZ4 decompression failed for {}: {e}",
                    String::from_utf8_lossy(&chunk_name)
                ))
            })?
        } else if compressed_size > 0 && uncompressed_size == 0 {
            raw_payload.to_vec()
        } else if compressed_size == 0 {
            raw_payload.to_vec()
        } else {
            // compressed_size == uncompressed_size can still be LZ4-compressed
            // data of the same size; try LZ4 then fall back to raw.
            lz4_flex::decompress(raw_payload, uncompressed_size as usize)
                .unwrap_or_else(|_| raw_payload.to_vec())
        };

        if &chunk_name == b"META" {
            let mut mc = Cursor::new(&data);
            while mc.remaining() > 0 {
                let Ok(k) = mc.string() else { break };
                let Ok(v) = mc.string() else { break };
                metadata.insert(k, v);
            }
        }
        if &chunk_name == b"SSTR" {
            let mut sc = Cursor::new(&data);
            let _version = sc.u32()?;
            let num_entries = sc.u32()?;
            for _ in 0..num_entries {
                let _md5 = sc.take(16)?;
                let bytes = sc.bytes()?;
                shared_strings.push(bytes);
            }
        }

        let is_end = &chunk_name == b"END\0";
        chunks.push(BinaryChunk {
            name: chunk_name,
            compressed_size,
            uncompressed_size,
            data,
        });
        if is_end {
            break;
        }
    }

    Ok(BinaryFile {
        num_classes,
        num_instances,
        chunks,
        metadata,
        shared_strings,
    })
}

struct InstClass {
    class_id: u32,
    class_name: String,
    referents: Vec<i32>,
}

fn resolve_binary_refs(v: &Value, ref_map: &HashMap<i32, InstanceId>) -> Value {
    match v {
        Value::String(s) => {
            if let Some(rest) = s.strip_prefix("\u{1}BREF:") {
                match rest.parse::<i32>() {
                    Ok(r) => match ref_map.get(&r) {
                        Some(id) => Value::Instance(*id),
                        None => Value::Nil,
                    },
                    Err(_) => Value::Nil,
                }
            } else {
                v.clone()
            }
        }
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|x| resolve_binary_refs(x, ref_map))
                .collect(),
        ),
        Value::Map(m) => {
            let mut out = BTreeMap::new();
            for (k, val) in m {
                out.insert(k.clone(), resolve_binary_refs(val, ref_map));
            }
            Value::Map(out)
        }
        _ => v.clone(),
    }
}

/// Decode a binary Roblox byte slice into a [`Scene`].
///
/// Returns [`FormatError::UnsupportedChunk`] for unrecognized chunks and
/// [`FormatError::UnsupportedProperty`] for property type ids outside the
/// supported set.  See the module docs for the exact supported subset.
pub fn parse_binary(bytes: &[u8]) -> Result<Scene, FormatError> {
    let bfile = parse_binary_file(bytes)?;

    for chunk in &bfile.chunks {
        let tag = chunk.name_str();
        match tag.as_str() {
            "META" | "SSTR" | "INST" | "PROP" | "PRNT" | "END\0" => {}
            unknown => {
                return Err(FormatError::UnsupportedChunk {
                    name: unknown.to_string(),
                });
            }
        }
    }

    // 1. Decode INST chunks.
    let mut classes: Vec<InstClass> = Vec::new();
    for chunk in bfile.chunks.iter().filter(|c| &c.name == b"INST") {
        let mut c = Cursor::new(&chunk.data);
        let class_id = c.u32()?;
        let class_name = c.string()?;
        let object_format = c.u8()?;
        let count = c.u32()? as usize;
        if count > 1_000_000 {
            return Err(FormatError::Binary(format!(
                "unreasonable instance count {count} in INST"
            )));
        }
        let mut referents = Vec::with_capacity(count);
        for _ in 0..count {
            referents.push(c.i32()?);
        }
        // In object_format 1, a one-byte service marker follows each referent.
        if object_format == 1 {
            let _markers = c.take(count)?;
        } else if object_format != 0 {
            return Err(FormatError::Binary(format!(
                "unsupported INST object_format {object_format}"
            )));
        }
        classes.push(InstClass {
            class_id,
            class_name,
            referents,
        });
    }

    // 2. Create scene and map referents -> InstanceIds (DataModel maps to root).
    let mut scene = Scene::new();
    let root_id = scene.root;
    for (k, v) in &bfile.metadata {
        scene.set_property(root_id, k, Value::String(v.clone()));
    }
    let mut ref_to_id: HashMap<i32, InstanceId> = HashMap::new();
    let mut class_counts: HashMap<u32, usize> = HashMap::new();
    let mut ordered: Vec<(u32, String, i32)> = Vec::new();
    let mut data_model_ref: Option<i32> = None;

    for cls in &classes {
        class_counts.insert(cls.class_id, cls.referents.len());
        for r in &cls.referents {
            if ref_to_id.contains_key(r) {
                return Err(FormatError::Binary(format!(
                    "duplicate instance referent {r}"
                )));
            }
            if cls.class_name == "DataModel" {
                ref_to_id.insert(*r, root_id);
                data_model_ref = Some(*r);
                continue;
            }
            let id = scene.next_id;
            scene.next_id += 1;
            ref_to_id.insert(*r, id);
            scene.instances.insert(
                id,
                rbx_core::Instance {
                    id,
                    class_name: cls.class_name.clone(),
                    name: cls.class_name.clone(),
                    parent: None,
                    children: Vec::new(),
                    properties: BTreeMap::new(),
                    enabled: true,
                },
            );
            ordered.push((cls.class_id, cls.class_name.clone(), *r));
        }
    }

    // 3. Decode PROP chunks.  Each PROP chunk stores values for every instance
    // of its class, in the order the instances appeared in INST.
    for chunk in bfile.chunks.iter().filter(|c| &c.name == b"PROP") {
        let mut c = Cursor::new(&chunk.data);
        let class_id = c.u32()?;
        let prop_name = c.string()?;
        let type_id = c.u8()?;
        let Some(count) = class_counts.get(&class_id).copied() else {
            return Err(FormatError::Binary(format!(
                "PROP chunk references unknown class_id {class_id}"
            )));
        };
        let Some(cls) = classes.iter().find(|cl| cl.class_id == class_id) else {
            return Err(FormatError::Binary(format!(
                "PROP chunk references unknown class_id {class_id}"
            )));
        };
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            let v = decode_value(&mut c, type_id, &bfile.shared_strings).map_err(|e| match e {
                FormatError::UnsupportedProperty { type_id, .. } => {
                    FormatError::UnsupportedProperty {
                        class_name: cls.class_name.clone(),
                        property: prop_name.clone(),
                        type_id,
                    }
                }
                other => other,
            })?;
            values.push(resolve_binary_refs(&v, &ref_to_id));
        }
        if c.remaining() != 0 {
            return Err(FormatError::Binary(format!(
                "PROP {}.{} has {} trailing bytes",
                cls.class_name,
                prop_name,
                c.remaining()
            )));
        }
        for (r, v) in cls.referents.iter().zip(values.into_iter()) {
            let id = *ref_to_id.get(r).unwrap();
            if id == root_id {
                if prop_name == "Name" {
                    if let Value::String(s) = &v {
                        scene.instances.get_mut(&root_id).unwrap().name = s.clone();
                        scene
                            .instances
                            .get_mut(&root_id)
                            .unwrap()
                            .properties
                            .insert("Name".to_string(), v.clone());
                    }
                } else {
                    scene
                        .instances
                        .get_mut(&root_id)
                        .unwrap()
                        .properties
                        .insert(prop_name.clone(), v.clone());
                }
                continue;
            }
            if let Some(inst) = scene.instances.get_mut(&id) {
                if prop_name == "Name" {
                    if let Value::String(s) = &v {
                        inst.name = s.clone();
                        inst.properties.insert("Name".to_string(), v.clone());
                        continue;
                    }
                }
                if prop_name == "Enabled" {
                    if let Value::Bool(b) = &v {
                        inst.enabled = *b;
                    }
                }
                inst.properties.insert(prop_name.clone(), v);
            }
        }
    }
    let _ = &data_model_ref;

    // 4. Decode PRNT chunks: u32 version (must be 0), u32 count, then pairs of
    // i32 child referent / parent referent (-1 or missing means root).
    let mut parent_links: Vec<(i32, i32)> = Vec::new();
    for chunk in bfile.chunks.iter().filter(|c| &c.name == b"PRNT") {
        let mut c = Cursor::new(&chunk.data);
        let version = c.u32()?;
        if version != 0 {
            return Err(FormatError::Binary(format!(
                "unsupported PRNT version {version}"
            )));
        }
        let count = c.u32()? as usize;
        for _ in 0..count {
            let child = c.i32()?;
            let parent = c.i32()?;
            parent_links.push((child, parent));
        }
        if c.remaining() != 0 {
            return Err(FormatError::Binary(format!(
                "PRNT chunk has {} trailing bytes",
                c.remaining()
            )));
        }
    }

    let mut parent_map: HashMap<InstanceId, Option<InstanceId>> = HashMap::new();
    for (child_ref, parent_ref) in parent_links {
        let Some(child_id) = ref_to_id.get(&child_ref).copied() else {
            continue;
        };
        if child_id == root_id {
            continue;
        }
        let pid = if parent_ref < 0 {
            Some(root_id)
        } else {
            Some(ref_to_id.get(&parent_ref).copied().unwrap_or(root_id))
        };
        parent_map.insert(child_id, pid);
    }
    // Instances not mentioned in PRNT are attached to root.
    for (_, _, referent) in &ordered {
        if let Some(id) = ref_to_id.get(referent) {
            parent_map.entry(*id).or_insert(Some(root_id));
        }
    }
    for (child_id, parent_id) in parent_map {
        if let Some(pid) = parent_id {
            if pid == child_id {
                continue;
            }
            if let Some(pinst) = scene.instances.get_mut(&pid) {
                if !pinst.children.contains(&child_id) {
                    pinst.children.push(child_id);
                }
            }
            if let Some(cinst) = scene.instances.get_mut(&child_id) {
                cinst.parent = Some(pid);
            }
        }
    }

    scene.version = scene.version.wrapping_add(1);
    Ok(scene)
}

/// Encode a single property value to binary format.
fn encode_value(w: &mut Writer, v: &Value) -> Result<u8, FormatError> {
    match v {
        Value::String(s) => {
            w.string(s);
            Ok(0x01)
        }
        Value::Bool(b) => {
            w.bool(*b);
            Ok(0x02)
        }
        Value::Number(n) => {
            // Try to encode as int32 if it's a whole number
            if n.fract() == 0.0 && *n >= i32::MIN as f64 && *n <= i32::MAX as f64 {
                w.i32(*n as i32);
                Ok(0x03)
            } else if *n >= f32::MIN as f64 && *n <= f32::MAX as f64 {
                w.f32(*n as f32);
                Ok(0x04)
            } else {
                w.f64(*n);
                Ok(0x05)
            }
        }
        Value::Vector2(v2) => {
            w.f32(v2[0]);
            w.f32(v2[1]);
            Ok(0x0A) // 0x0A = Vector2
        }
        Value::Vector3(v3) => {
            w.f32(v3[0]);
            w.f32(v3[1]);
            w.f32(v3[2]);
            Ok(0x0B) // 0x0B = Vector3
        }
        Value::Color3(c3) => {
            w.f32(c3[0]);
            w.f32(c3[1]);
            w.f32(c3[2]);
            Ok(0x09) // 0x09 = Color3
        }
        Value::Map(m) => {
            // UDim: { Scale, Offset }
            if m.len() == 2 && m.contains_key("Scale") && m.contains_key("Offset") {
                if let (Some(Value::Number(scale)), Some(Value::Number(offset))) =
                    (m.get("Scale"), m.get("Offset"))
                {
                    w.f32(*scale as f32);
                    w.i32(*offset as i32);
                    return Ok(0x06);
                }
            }
            
            // UDim2: { X: {Scale, Offset}, Y: {Scale, Offset} }
            if m.len() == 2 && m.contains_key("X") && m.contains_key("Y") {
                if let (Some(Value::Map(x)), Some(Value::Map(y))) = (m.get("X"), m.get("Y")) {
                    if let (Some(Value::Number(xs)), Some(Value::Number(xo)),
                            Some(Value::Number(ys)), Some(Value::Number(yo))) =
                        (x.get("Scale"), x.get("Offset"), y.get("Scale"), y.get("Offset"))
                    {
                        w.f32(*xs as f32);
                        w.i32(*xo as i32);
                        w.f32(*ys as f32);
                        w.i32(*yo as i32);
                        return Ok(0x07); // UDim2
                    }
                }
            }
            
            // CFrame: { position, rotation } or { X, Y, Z, ... }
            // Try structured CFrame first (from cframe_to_value)
            if let Some(cf) = crate::datatypes::cframe_from_value(&Value::Map(m.clone())) {
                // Write position (3 floats)
                w.f32(cf.position.x);
                w.f32(cf.position.y);
                w.f32(cf.position.z);
                // Write rotation matrix (9 floats, row-major)
                for &r in &cf.rotation {
                    w.f32(r);
                }
                return Ok(0x0C); // CFrame
            }
            
            // Fallback: encode map as JSON string
            w.string(&serde_json::to_string(m).unwrap_or_else(|_| "{}".to_string()));
            Ok(0x01)
        }
        Value::Array(_) => {
            // Encode array as JSON string (Roblox has no native array property type in v1)
            w.string(&serde_json::to_string(v).unwrap_or_else(|_| "[]".to_string()));
            Ok(0x01)
        }
        Value::Instance(id) => {
            // Encode instance ref by ID
            w.i32(*id as i32);
            Ok(0x0E) // 0x0E = Ref
        }
        Value::Nil => {
            w.i32(-1);
            Ok(0x0E) // 0x0E = Ref (nil)
        }
        Value::Bytes(b) => {
            w.bytes(b);
            Ok(0x1D) // 0x1D = BinaryString (terrain data)
        }
    }
}

/// Encode a [`Scene`] to binary .rbxl format (v1 Roblox 0.751.0).
pub fn write_binary(scene: &Scene) -> Result<Vec<u8>, FormatError> {
    let mut result = Vec::new();

    // 1. Write header (32 bytes)
    result.extend_from_slice(BINARY_MAGIC); // 14 bytes
    result.extend_from_slice(&0u16.to_le_bytes()); // version = 0 (2 bytes)
    result.extend_from_slice(&0u32.to_le_bytes()); // num_classes placeholder (4 bytes)
    result.extend_from_slice(&0u32.to_le_bytes()); // num_instances placeholder (4 bytes)
    result.extend_from_slice(&0u32.to_le_bytes()); // reserved1 (4 bytes)
    result.extend_from_slice(&0u32.to_le_bytes()); // reserved2 (4 bytes)
    // Total: 14 + 2 + 4 + 4 + 4 + 4 = 32 bytes

    // 2. Build class map: class_name -> (class_id, instance_ids_in_order)
    // Assign class IDs in discovery order (DataModel = 0)
    let mut class_map: HashMap<String, (u32, Vec<InstanceId>)> = HashMap::new();
    let mut class_counter = 0u32;

    // DataModel is always class 0
    class_map.insert("DataModel".to_string(), (class_counter, vec![scene.root]));
    class_counter += 1;

    // Collect other instances by class, preserving discovery order
    for inst in scene.instances.values() {
        if inst.id == scene.root {
            continue;
        }
        if !class_map.contains_key(&inst.class_name) {
            class_map.insert(inst.class_name.clone(), (class_counter, Vec::new()));
            class_counter += 1;
        }
        if let Some((_, ref mut ids)) = class_map.get_mut(&inst.class_name) {
            ids.push(inst.id);
        }
    }

    // Update header with final counts
    let num_classes = class_map.len() as u32;
    let num_instances = scene.instances.len() as u32;
    result[14..18].copy_from_slice(&num_classes.to_le_bytes());
    result[18..22].copy_from_slice(&num_instances.to_le_bytes());

    // 3. Write META chunk (DataModel properties)
    let mut meta_data = Writer::new();
    if let Some(root_inst) = scene.get(scene.root) {
        let entries: Vec<_> = root_inst.properties.iter().collect();
        meta_data.u32(entries.len() as u32);
        for (k, v) in entries {
            meta_data.string(k);
            if let Value::String(s) = v {
                meta_data.string(s);
            } else {
                // Encode non-string values as JSON
                meta_data.string(&serde_json::to_string(v).unwrap_or_else(|_| "null".to_string()));
            }
        }
    } else {
        meta_data.u32(0); // No metadata entries
    }
    write_chunk(&mut result, b"META", meta_data.finish())?;

    // 4. Write SSTR chunk (shared string table, empty for v1 simplicity)
    let mut sstr_data = Writer::new();
    sstr_data.u32(0); // version
    sstr_data.u32(0); // num_entries
    write_chunk(&mut result, b"SSTR", sstr_data.finish())?;

    // 5. Write INST chunks (one per class)
    // Sort by class_id to ensure deterministic output
    let mut sorted_classes: Vec<_> = class_map.iter().collect();
    sorted_classes.sort_by_key(|(_, (class_id, _))| *class_id);
    
    for (class_name, (class_id, instance_ids)) in sorted_classes {
        let mut inst_data = Writer::new();
        inst_data.u32(*class_id);
        inst_data.string(class_name);
        inst_data.u8(0); // object_format = 0 (simple, no service markers)
        inst_data.u32(instance_ids.len() as u32);
        // Write referents as simple i32 (instance ID)
        for &id in instance_ids {
            inst_data.i32(id as i32);
        }
        write_chunk(&mut result, b"INST", inst_data.finish())?;
    }

    // 6. Write PROP chunks (properties per class)
    for (class_name, (class_id, instance_ids)) in sorted_classes.iter() {
        // Collect all property names for this class
        let mut all_props: BTreeMap<String, Vec<(InstanceId, Value)>> = BTreeMap::new();
        
        for &id in *instance_ids {
            if let Some(inst) = scene.get(id) {
                for (prop_name, value) in &inst.properties {
                    all_props
                        .entry(prop_name.clone())
                        .or_insert_with(Vec::new)
                        .push((id, value.clone()));
                }
            }
        }

        // Write a PROP chunk for each property
        for (prop_name, values_unsorted) in all_props {
            // Reorder values to match instance_ids order
            let mut prop_values = vec![Value::Nil; instance_ids.len()];
            for (id, value) in values_unsorted {
                if let Some(idx) = instance_ids.iter().position(|&iid| iid == id) {
                    prop_values[idx] = value;
                }
            }

            let mut prop_data = Writer::new();
            prop_data.u32(**class_id);
            prop_data.string(&prop_name);

            // Determine type_id from first non-nil value
            let mut type_id = 0x01u8; // default to string
            for val in &prop_values {
                if !val.is_nil() {
                    type_id = encode_value(&mut Writer::new(), val)?;
                    break;
                }
            }
            prop_data.u8(type_id);

            // Encode all values in order (including nils as defaults)
            for val in prop_values {
                if val.is_nil() {
                    // Write default for type
                    encode_default(&mut prop_data, type_id)?;
                } else {
                    encode_value(&mut prop_data, &val)?;
                }
            }

            write_chunk(&mut result, b"PROP", prop_data.finish())?;
        }
    }

    // 7. Write PRNT chunk (parent links)
    let mut prnt_data = Writer::new();
    prnt_data.u8(0); // version
    
    // Collect all child-parent pairs (excluding DataModel)
    let mut parent_links: Vec<(InstanceId, InstanceId)> = Vec::new();
    for inst in scene.instances.values() {
        if inst.id == scene.root {
            continue;
        }
        if let Some(parent_id) = inst.parent {
            parent_links.push((inst.id, parent_id));
        }
    }
    
    prnt_data.u32(parent_links.len() as u32);
    for (child_id, parent_id) in parent_links {
        prnt_data.i32(child_id as i32);
        prnt_data.i32(parent_id as i32);
    }
    write_chunk(&mut result, b"PRNT", prnt_data.finish())?;

    // 8. Write END chunk
    write_chunk(&mut result, b"END\0", Vec::new())?;

    Ok(result)
}

/// Write default value for a given type_id.
fn encode_default(w: &mut Writer, type_id: u8) -> Result<(), FormatError> {
    match type_id {
        0x01 => w.string(""),          // String
        0x02 => w.bool(false),         // Bool
        0x03 => w.i32(0),              // Int32
        0x04 => w.f32(0.0),            // Float
        0x05 => w.f64(0.0),            // Double
        0x06 => {                      // UDim
            w.f32(0.0);
            w.i32(0);
        }
        0x07 => {                      // UDim2
            w.f32(0.0);
            w.i32(0);
            w.f32(0.0);
            w.i32(0);
        }
        0x08 => w.i32(1),              // BrickColor (White = 1)
        0x09 => {                      // Color3
            w.f32(0.0);
            w.f32(0.0);
            w.f32(0.0);
        }
        0x0A => {                      // Vector2
            w.f32(0.0);
            w.f32(0.0);
        }
        0x0B => {                      // Vector3
            w.f32(0.0);
            w.f32(0.0);
            w.f32(0.0);
        }
        0x0C => {                      // CFrame (identity)
            w.f32(0.0);
            w.f32(0.0);
            w.f32(0.0);
            // Identity rotation matrix
            w.f32(1.0); w.f32(0.0); w.f32(0.0);
            w.f32(0.0); w.f32(1.0); w.f32(0.0);
            w.f32(0.0); w.f32(0.0); w.f32(1.0);
        }
        0x0D => w.u32(0),              // Enum
        0x0E => w.i32(-1),             // Ref (nil)
        0x10 => {                      // Vector3int16
            w.i16(0);
            w.i16(0);
            w.i16(0);
        }
        0x12 => {                      // NumberRange
            w.f32(0.0);
            w.f32(0.0);
        }
        0x13 => {                      // Rect
            w.f32(0.0);
            w.f32(0.0);
            w.f32(0.0);
            w.f32(0.0);
        }
        _ => w.string(""),             // Fallback to empty string
    }
    Ok(())
}

/// Write a chunk to the binary file buffer.
fn write_chunk(result: &mut Vec<u8>, name: &[u8; 4], data: Vec<u8>) -> Result<(), FormatError> {
    result.extend_from_slice(name);

    // Compress with LZ4 if beneficial
    let compressed = lz4_flex::compress(&data);
    let use_compressed = compressed.len() < data.len();

    let compressed_size = if use_compressed {
        compressed.len() as u32
    } else {
        0u32
    };
    let uncompressed_size = data.len() as u32;

    result.extend_from_slice(&compressed_size.to_le_bytes());
    result.extend_from_slice(&uncompressed_size.to_le_bytes());
    result.extend_from_slice(&0u32.to_le_bytes()); // reserved

    if use_compressed {
        result.extend_from_slice(&compressed);
    } else {
        result.extend_from_slice(&data);
    }

    Ok(())
}
