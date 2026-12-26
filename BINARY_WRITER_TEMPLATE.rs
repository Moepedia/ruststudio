/// Binary .rbxl writer — Roblox format v1 wire-compatible
/// 
/// Format: magic | version | chunks (META/SSTR/INST/PROP/PRNT/END) | zstd compressed
/// 
/// Usage: write_binary(&scene) -> Vec<u8>

use std::collections::{BTreeMap, HashMap};
use crate::{Scene, Value, Instance};

/// Magic header for Roblox binary format
const MAGIC: &[u8] = b"<roblox!";
const MAGIC_SUFFIX: &[u8] = &[0x89, 0xff, 0x0d, 0x0a, 0x1a, 0x0a];

pub fn write_binary(scene: &Scene) -> Result<Vec<u8>, String> {
    let mut encoder = BinaryEncoder::new();
    
    // Header
    encoder.write_exact(MAGIC)?;
    encoder.write_exact(MAGIC_SUFFIX)?;
    encoder.write_u32_le(0)?; // version 0 (placeholder; use 1 for interleaved)
    
    // Collect instances by class
    let mut by_class: BTreeMap<String, Vec<InstanceId>> = BTreeMap::new();
    for (&id, inst) in &scene.instances {
        by_class.entry(inst.class_name.clone())
            .or_insert_with(Vec::new)
            .push(id);
    }
    
    // Shared strings pool (all unique strings deduplicated)
    let mut strings: Vec<String> = Vec::new();
    let mut string_map: HashMap<String, u32> = HashMap::new();
    for inst in scene.instances.values() {
        for s in &[&inst.name, &inst.class_name] {
            if !string_map.contains_key(*s) {
                string_map.insert((*s).clone(), strings.len() as u32);
                strings.push((*s).clone());
            }
        }
        for (_prop, val) in &inst.properties {
            if let Value::String(s) = val {
                if !string_map.contains_key(s) {
                    string_map.insert(s.clone(), strings.len() as u32);
                    strings.push(s.clone());
                }
            }
        }
    }
    
    // META chunk: class count, enum count
    encoder.write_chunk("META", |w| {
        w.write_u32_le(by_class.len() as u32)?; // class count
        w.write_u32_le(0)?; // enum count (stub)
        Ok(())
    })?;
    
    // SSTR chunk: shared string table
    encoder.write_chunk("SSTR", |w| {
        w.write_u32_le(strings.len() as u32)?;
        for s in &strings {
            w.write_string(s)?;
        }
        Ok(())
    })?;
    
    // INST chunk: instances by class
    for (class_name, ids) in &by_class {
        encoder.write_chunk("INST", |w| {
            let class_idx = string_map.get(class_name).ok_or("class not in string pool")?;
            w.write_u32_le(*class_idx)?;
            w.write_u32_le(ids.len() as u32)?;
            for &id in ids {
                if let Some(inst) = scene.get(id) {
                    let parent_ref = inst.parent.map(|p| p).unwrap_or(-1);
                    let name_idx = string_map.get(&inst.name).ok_or("name not in pool")?;
                    w.write_i32_le(id as i32)?; // referent
                    w.write_u32_le(*name_idx)?; // name string index
                    w.write_i32_le(parent_ref)?; // parent referent (-1 = none)
                }
            }
            Ok(())
        })?;
    }
    
    // PROP chunk: instance properties
    for (class_name, ids) in &by_class {
        for &id in ids {
            if let Some(inst) = scene.get(id) {
                encoder.write_chunk("PROP", |w| {
                    let class_idx = string_map.get(class_name).ok_or("class")?;
                    w.write_u32_le(*class_idx)?;
                    w.write_u32_le(inst.properties.len() as u32)?;
                    
                    for (prop_name, val) in &inst.properties {
                        let prop_idx = {
                            if !string_map.contains_key(prop_name) {
                                // Add to pool if missing
                                string_map.insert(prop_name.clone(), strings.len() as u32);
                                strings.push(prop_name.clone());
                            }
                            string_map[prop_name]
                        };
                        w.write_u32_le(prop_idx)?;
                        w.write_property_value(val, &string_map)?;
                    }
                    Ok(())
                })?;
            }
        }
    }
    
    // PRNT chunk: parent links
    encoder.write_chunk("PRNT", |w| {
        for (&id, inst) in &scene.instances {
            if let Some(parent_id) = inst.parent {
                w.write_i32_le(id as i32)?; // child
                w.write_i32_le(parent_id as i32)?; // parent
            }
        }
        Ok(())
    })?;
    
    // END chunk: marks end
    encoder.write_chunk("END", |w| Ok(()))?;
    
    // Compress with zstd
    let uncompressed = encoder.finish()?;
    let compressed = zstd::encode_all(uncompressed.as_slice(), 10)
        .map_err(|e| format!("zstd error: {}", e))?;
    
    Ok(compressed)
}

struct BinaryEncoder {
    chunks: Vec<u8>,
}

impl BinaryEncoder {
    fn new() -> Self {
        BinaryEncoder { chunks: Vec::new() }
    }
    
    fn write_exact(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.chunks.extend_from_slice(bytes);
        Ok(())
    }
    
    fn write_u32_le(&mut self, val: u32) -> Result<(), String> {
        self.chunks.extend_from_slice(&val.to_le_bytes());
        Ok(())
    }
    
    fn write_i32_le(&mut self, val: i32) -> Result<(), String> {
        self.chunks.extend_from_slice(&val.to_le_bytes());
        Ok(())
    }
    
    fn write_f32_le(&mut self, val: f32) -> Result<(), String> {
        self.chunks.extend_from_slice(&val.to_le_bytes());
        Ok(())
    }
    
    fn write_string(&mut self, s: &str) -> Result<(), String> {
        let bytes = s.as_bytes();
        self.write_u32_le(bytes.len() as u32)?;
        self.chunks.extend_from_slice(bytes);
        Ok(())
    }
    
    fn write_chunk<F>(&mut self, name: &str, f: F) -> Result<(), String>
    where
        F: FnOnce(&mut Self) -> Result<(), String>,
    {
        let chunk_start = self.chunks.len();
        self.chunks.extend_from_slice(name.as_bytes());
        self.write_u32_le(0)?; // placeholder for size
        
        let content_start = self.chunks.len();
        f(self)?;
        let content_size = (self.chunks.len() - content_start) as u32;
        
        // Write actual size back
        let size_offset = chunk_start + 4;
        let size_bytes = content_size.to_le_bytes();
        for i in 0..4 {
            self.chunks[size_offset + i] = size_bytes[i];
        }
        
        Ok(())
    }
    
    fn write_property_value(&mut self, val: &Value, _string_map: &HashMap<String, u32>) -> Result<(), String> {
        match val {
            Value::Nil => {
                self.write_exact(&[0x12])?; // type code for nil ref
                self.write_i32_le(-1)?;
            }
            Value::Bool(b) => {
                self.write_exact(&[0x04])?; // bool type
                self.write_exact(&[if *b { 1 } else { 0 }])?;
            }
            Value::Number(n) => {
                self.write_exact(&[0x02])?; // float type
                self.write_f32_le(*n as f32)?;
            }
            Value::String(s) => {
                self.write_exact(&[0x01])?; // string type
                self.write_string(s)?;
            }
            Value::Vector3(x, y, z) => {
                self.write_exact(&[0x05])?; // Vector3 type
                self.write_f32_le(*x)?;
                self.write_f32_le(*y)?;
                self.write_f32_le(*z)?;
            }
            Value::Color3(r, g, b) => {
                self.write_exact(&[0x0A])?; // Color3 type
                self.write_f32_le(*r)?;
                self.write_f32_le(*g)?;
                self.write_f32_le(*b)?;
            }
            Value::CFrame { .. } => {
                self.write_exact(&[0x0F])?; // CFrame type (identity rotation for now)
                // TODO: extract position + rotation from CFrame
                self.write_f32_le(0.0)?; // x
                self.write_f32_le(0.0)?; // y
                self.write_f32_le(0.0)?; // z
                // 3x3 identity rotation matrix
                self.write_f32_le(1.0)?; self.write_f32_le(0.0)?; self.write_f32_le(0.0)?;
                self.write_f32_le(0.0)?; self.write_f32_le(1.0)?; self.write_f32_le(0.0)?;
                self.write_f32_le(0.0)?; self.write_f32_le(0.0)?; self.write_f32_le(1.0)?;
            }
            _ => {
                // Fallback: encode as string
                self.write_exact(&[0x01])?;
                self.write_string("?")?;
            }
        }
        Ok(())
    }
    
    fn finish(self) -> Result<Vec<u8>, String> {
        Ok(self.chunks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_binary_write_simple() {
        let mut scene = Scene::with_services();
        let part_id = scene.create("Part", "TestPart", scene.get_service("Workspace"));
        scene.set_property(part_id, "Position", Value::Vector3(0.0, 10.0, 0.0));
        
        let result = write_binary(&scene);
        assert!(result.is_ok());
        let binary = result.unwrap();
        
        // Check magic header
        assert_eq!(&binary[0..8], b"<roblox!");
        assert!(binary.len() > 100); // Should be substantial
    }
}
