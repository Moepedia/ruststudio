//! Studio component type names extracted from `ComponentTypes.d.luau`.
//!
//! The bundled `data/component_types.json` was generated from the local
//! Roblox Studio package's Luau declaration file for interoperability use.

use std::sync::OnceLock;

/// Extract exported type names from a `ComponentTypes.d.luau` source string.
/// Names are returned in declaration order, de-duplicated.
pub fn parse_component_types(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in source.lines() {
        let line = line.trim_start();
        let Some(rest) = line.strip_prefix("export type ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() && !names.iter().any(|n| n == &name) {
            names.push(name);
        }
    }
    names
}

/// The 68 component type names embedded in this crate.
pub fn component_types() -> &'static [String] {
    static TYPES: OnceLock<Vec<String>> = OnceLock::new();
    TYPES.get_or_init(|| {
        serde_json::from_str(include_str!("../data/component_types.json"))
            .expect("bundled component_types.json must be valid")
    })
}

/// Number of bundled component type names.
pub fn component_type_count() -> usize {
    component_types().len()
}

/// Look up a component type name (case-sensitive).
pub fn find_component_type(name: &str) -> Option<&'static str> {
    component_types()
        .iter()
        .find(|n| n.as_str() == name)
        .map(String::as_str)
}
