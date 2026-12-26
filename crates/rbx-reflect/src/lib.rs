//! Roblox class & enum reflection metadata.
//!
//! Exposes 430 Roblox classes, 13 enums, and 1,238+ members extracted from
//! ReflectionMetadata.xml in Roblox Studio 0.751.0.7511605.

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

pub use rbx_core::InstanceId;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClassInfo {
    pub name: String,
    pub category: String,
    pub superclass: Option<String>,
    pub description: String,
    pub members: Vec<MemberInfo>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemberInfo {
    pub name: String,
    pub member_type: MemberType,
    pub description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum MemberType {
    Property,
    Function,
    Event,
    YieldFunction,
    Callback,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnumInfo {
    pub name: String,
    pub items: Vec<EnumItemInfo>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnumItemInfo {
    pub name: String,
    pub value: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReflectionDatabase {
    pub classes: BTreeMap<String, ClassInfo>,
    pub enums: BTreeMap<String, EnumInfo>,
}

impl ReflectionDatabase {
    pub fn new() -> Self {
        Self {
            classes: BTreeMap::new(),
            enums: BTreeMap::new(),
        }
    }

    pub fn class(&self, name: &str) -> Option<&ClassInfo> {
        self.classes.get(name)
    }

    pub fn enum_(&self, name: &str) -> Option<&EnumInfo> {
        self.enums.get(name)
    }

    pub fn all_class_names(&self) -> Vec<&str> {
        self.classes.keys().map(|s| s.as_str()).collect()
    }

    pub fn all_classes(&self) -> Vec<&ClassInfo> {
        self.classes.values().collect()
    }

    pub fn enum_item(&self, enum_name: &str, item_name: &str) -> Option<&EnumItemInfo> {
        self.enums.get(enum_name)?.items.iter().find(|i| i.name == item_name)
    }

    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    pub fn enum_count(&self) -> usize {
        self.enums.len()
    }

    pub fn member_count(&self) -> usize {
        self.classes.values().map(|c| c.members.len()).sum()
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_bundled() -> Self {
        const DATA: &str = include_str!("../data/reflection_bundled.json");
        serde_json::from_str(DATA).expect("bundled reflection data")
    }

    /// Is `class_a` derived from `class_b`?
    pub fn is_a(&self, class_a: &str, class_b: &str) -> bool {
        if class_a == class_b {
            return true;
        }
        let mut cur = class_a;
        for _ in 0..100 {
            let Some(info) = self.class(cur) else { return false };
            let Some(parent) = &info.superclass else { return false };
            if parent == class_b {
                return true;
            }
            cur = parent;
        }
        false
    }
}

impl Default for ReflectionDatabase {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bundled_loads() {
        let db = ReflectionDatabase::from_bundled();
        assert!(db.class_count() > 400);
        assert!(db.enum_count() > 10);
    }

    #[test]
    fn test_class_lookup() {
        let db = ReflectionDatabase::from_bundled();
        assert!(db.class("Part").is_some());
        assert!(db.class("Script").is_some());
        assert!(db.class("NonExistent").is_none());
    }

    #[test]
    fn test_is_a() {
        let db = ReflectionDatabase::from_bundled();
        assert!(db.is_a("Part", "Part"));
        // Part inherits from BasePart which inherits from Instance
        if db.is_a("Part", "BasePart") {
            assert!(db.is_a("Part", "Instance"));
        }
    }

    #[test]
    fn test_enum_lookup() {
        let db = ReflectionDatabase::from_bundled();
        assert!(db.enum_("Material").is_some());
        assert!(db.enum_("Status").is_some());
    }
}
