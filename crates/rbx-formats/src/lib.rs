//! Roblox place and model format serialization/deserialization.
//!
//! Supports Roblox XML format (`.rbxlx`, `.rbxmx`) reading/writing and
//! binary format (`.rbxl`, `.rbxm`) detection and chunk parsing.

pub mod binary;
pub mod error;
pub mod xml_io;

use std::path::Path;

pub use binary::{detect_format, parse_binary, parse_binary_file, write_binary, BinaryChunk, BinaryFile, FileFormat};
pub use error::FormatError;
pub use xml_io::{parse_xml, write_xml};

use rbx_core::Scene;

/// Load a Roblox place or model from disk (`.rbxlx`, `.rbxmx`, `.rbxl`, `.rbxm`).
/// Automatically detects binary vs XML format from file content.
pub fn load_place(path: &Path) -> Result<Scene, FormatError> {
    let bytes = std::fs::read(path)?;
    match detect_format(&bytes) {
        FileFormat::Xml => {
            let s = std::str::from_utf8(&bytes)
                .map_err(|e| FormatError::Xml(format!("invalid UTF-8: {e}")))?;
            parse_xml(s)
        }
        FileFormat::Binary => parse_binary(&bytes),
        FileFormat::Unknown => {
            // Attempt XML fallback
            if let Ok(s) = std::str::from_utf8(&bytes) {
                if let Ok(scene) = parse_xml(s) {
                    return Ok(scene);
                }
            }
            Err(FormatError::Invalid(
                "unrecognized file format: neither XML nor binary Roblox place".to_string(),
            ))
        }
    }
}

/// Save a [`Scene`] to disk as a Roblox XML place (`.rbxlx`).
pub fn save_place(scene: &Scene, path: &Path) -> Result<(), FormatError> {
    let xml_str = write_xml(scene);
    std::fs::write(path, xml_str.as_bytes())?;
    Ok(())
}

/// Save a [`Scene`] to disk as a Roblox binary place (`.rbxl`).
pub fn save_binary_place(scene: &Scene, path: &Path) -> Result<(), FormatError> {
    let bytes = write_binary(scene)?;
    std::fs::write(path, bytes)?;
    Ok(())
}
