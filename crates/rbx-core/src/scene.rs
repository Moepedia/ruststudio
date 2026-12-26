//! Scene graph: instances addressed by stable `InstanceId`s.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::datatypes::{cframe_from_value, cframe_to_value, CFrame};
use crate::defaults::default_properties;
use crate::value::Value;
use crate::InstanceId;

/// A single object in the scene graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Instance {
    pub id: InstanceId,
    pub class_name: String,
    pub name: String,
    pub parent: Option<InstanceId>,
    pub children: Vec<InstanceId>,
    pub properties: BTreeMap<String, Value>,
    pub enabled: bool,
}

/// Services created by [`Scene::with_services`], in display order.
pub const SERVICE_NAMES: &[&str] = &[
    "Workspace",
    "Lighting",
    "ReplicatedStorage",
    "ReplicatedFirst",
    "ServerScriptService",
    "ServerStorage",
    "StarterGui",
    "StarterPack",
    "StarterPlayer",
    "Players",
    "SoundService",
    "Teams",
    "Chat",
    "LocalizationService",
    "MaterialService",
    "TestService",
    "TextChatService",
];

/// Complete editable document: a root `DataModel` plus all instances.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub root: InstanceId,
    pub instances: HashMap<InstanceId, Instance>,
    pub next_id: InstanceId,
    /// Revision counter bumped on every mutation; consumers can use this as a
    /// cheap change signal ("changed" event hook).
    pub version: u64,
}

impl Default for Scene {
    fn default() -> Self {
        Scene::new()
    }
}

impl Scene {
    /// Create a scene with a single root `DataModel` instance (id 1).
    pub fn new() -> Self {
        let root_id: InstanceId = 1;
        let mut instances = HashMap::new();
        instances.insert(
            root_id,
            Instance {
                id: root_id,
                class_name: "DataModel".to_string(),
                name: "Game".to_string(),
                parent: None,
                children: Vec::new(),
                properties: BTreeMap::new(),
                enabled: true,
            },
        );
        Scene {
            root: root_id,
            instances,
            next_id: root_id + 1,
            version: 1,
        }
    }

    /// Create a scene with the standard Roblox services under the root.
    pub fn with_services() -> Self {
        let mut scene = Scene::new();
        for service in SERVICE_NAMES {
            scene.create(service, service, Some(scene.root));
        }
        scene
    }

    fn touch(&mut self) {
        self.version = self.version.wrapping_add(1);
        if self.version == 0 {
            self.version = 1;
        }
    }

    /// Create an instance and optionally parent it.  The name is written both
    /// to `Instance::name` and the `"Name"` property so lookups stay in sync.
    pub fn create(&mut self, class_name: &str, name: &str, parent: Option<InstanceId>) -> InstanceId {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);

        let mut properties = default_properties(class_name);
        properties.insert("Name".to_string(), Value::String(name.to_string()));

        let parent = parent.filter(|p| self.instances.contains_key(p) && *p != id);

        let inst = Instance {
            id,
            class_name: class_name.to_string(),
            name: name.to_string(),
            parent: None,
            children: Vec::new(),
            properties,
            enabled: true,
        };
        self.instances.insert(id, inst);
        if let Some(p) = parent {
            self.attach(id, p);
        }
        self.touch();
        id
    }

    fn attach(&mut self, id: InstanceId, parent: InstanceId) {
        if let Some(inst) = self.instances.get_mut(&id) {
            inst.parent = Some(parent);
        }
        if let Some(p) = self.instances.get_mut(&parent) {
            if !p.children.contains(&id) {
                p.children.push(id);
            }
        }
    }

    /// Remove an instance and all its descendants.  The root cannot be removed.
    pub fn remove(&mut self, id: InstanceId) -> bool {
        if id == self.root || !self.instances.contains_key(&id) {
            return false;
        }
        let parent = self.instances.get(&id).and_then(|i| i.parent);
        if let Some(p) = parent {
            if let Some(pinst) = self.instances.get_mut(&p) {
                pinst.children.retain(|c| *c != id);
            }
        }
        let all = self.descendants(id);
        for d in all {
            self.instances.remove(&d);
        }
        self.instances.remove(&id);
        self.touch();
        true
    }

    pub fn get(&self, id: InstanceId) -> Option<&Instance> {
        self.instances.get(&id)
    }

    pub fn get_mut(&mut self, id: InstanceId) -> Option<&mut Instance> {
        if self.instances.contains_key(&id) {
            self.touch();
            self.instances.get_mut(&id)
        } else {
            None
        }
    }

    /// Look up a direct child by exact name.
    pub fn find_child(&self, parent: InstanceId, name: &str) -> Option<InstanceId> {
        let p = self.instances.get(&parent)?;
        p.children
            .iter()
            .copied()
            .find(|cid| self.instances.get(cid).map(|c| c.name == name).unwrap_or(false))
    }

    /// Look up the first direct child that is (a subclass of) `class_name`.
    pub fn find_first_child_of_class(
        &self,
        parent: InstanceId,
        class_name: &str,
    ) -> Option<InstanceId> {
        let p = self.instances.get(&parent)?;
        p.children.iter().copied().find(|cid| {
            self.instances
                .get(cid)
                .map(|c| crate::classes::is_a_class(&c.class_name, class_name))
                .unwrap_or(false)
        })
    }

    /// True if `ancestor` is `id` or one of its ancestors.
    pub fn is_ancestor(&self, ancestor: InstanceId, id: InstanceId) -> bool {
        if ancestor == id {
            return true;
        }
        let mut cur = self.instances.get(&id).and_then(|i| i.parent);
        let mut guard = 0;
        while let Some(c) = cur {
            if c == ancestor {
                return true;
            }
            cur = self.instances.get(&c).and_then(|i| i.parent);
            guard += 1;
            if guard > self.instances.len() + 1 {
                break;
            }
        }
        false
    }

    /// Reparent an instance.  Rejects missing ids and cycles (parenting an
    /// instance to itself or one of its descendants).
    pub fn set_parent(&mut self, id: InstanceId, parent: Option<InstanceId>) -> bool {
        if !self.instances.contains_key(&id) {
            return false;
        }
        let old_parent = self.instances.get(&id).and_then(|i| i.parent);
        let new_parent = match parent {
            Some(p) => {
                if p == id || !self.instances.contains_key(&p) {
                    return false;
                }
                if self.is_ancestor(id, p) {
                    return false;
                }
                if id == self.root {
                    return false;
                }
                Some(p)
            }
            None => {
                if id == self.root {
                    return false;
                }
                None
            }
        };
        if old_parent == new_parent {
            return true;
        }
        if let Some(op) = old_parent {
            if let Some(opinst) = self.instances.get_mut(&op) {
                opinst.children.retain(|c| *c != id);
            }
        }
        if let Some(inst) = self.instances.get_mut(&id) {
            inst.parent = new_parent;
        }
        if let Some(np) = new_parent {
            if let Some(npinst) = self.instances.get_mut(&np) {
                if !npinst.children.contains(&id) {
                    npinst.children.push(id);
                }
            }
        }
        self.touch();
        true
    }

    /// Set a property.  `"Name"` must be a string and updates `Instance::name`;
    /// `"Parent"` accepts an `Instance` id or `Nil` and reparents.  Setting a
    /// `Color3`/`BrickColor`-related property also keeps `"BrickColor"` or the
    /// `"Color"` mirror untouched (callers can set both explicitly).
    pub fn set_property(&mut self, id: InstanceId, key: &str, value: Value) -> bool {
        if !self.instances.contains_key(&id) {
            return false;
        }
        match key {
            "Name" => {
                let Value::String(s) = value else {
                    return false;
                };
                if let Some(inst) = self.instances.get_mut(&id) {
                    inst.name = s.clone();
                    inst.properties.insert("Name".to_string(), Value::String(s));
                }
            }
            "Parent" => {
                let ok = match value {
                    Value::Nil => self.set_parent(id, None),
                    Value::Instance(p) => self.set_parent(id, Some(p)),
                    _ => false,
                };
                if !ok {
                    return false;
                }
                return true;
            }
            _ => {
                if let Some(inst) = self.instances.get_mut(&id) {
                    inst.properties.insert(key.to_string(), value);
                }
            }
        }
        self.touch();
        true
    }

    pub fn get_property(&self, id: InstanceId, key: &str) -> Option<&Value> {
        self.instances.get(&id)?.properties.get(key)
    }

    /// Convenience: `"Source"` string for scripts (empty if absent).
    pub fn source(&self, id: InstanceId) -> Option<&str> {
        self.get_property(id, "Source").and_then(|v| v.as_str())
    }

    pub fn get_cframe(&self, id: InstanceId) -> Option<CFrame> {
        self.get_property(id, "CFrame").and_then(cframe_from_value)
    }

    pub fn set_cframe(&mut self, id: InstanceId, cf: CFrame) -> bool {
        self.set_property(id, "CFrame", cframe_to_value(cf))
    }

    pub fn set_enabled(&mut self, id: InstanceId, enabled: bool) -> bool {
        if let Some(inst) = self.instances.get_mut(&id) {
            inst.enabled = enabled;
            inst.properties
                .insert("Enabled".to_string(), Value::Bool(enabled));
            self.touch();
            true
        } else {
            false
        }
    }

    /// Slash-separated name path omitting the scene root, e.g. `Workspace/Part`.
    pub fn full_name(&self, id: InstanceId) -> String {
        let Some(inst) = self.instances.get(&id) else {
            return String::new();
        };
        if id == self.root || inst.parent.is_none() {
            return inst.name.clone();
        }
        if inst.parent == Some(self.root) {
            return inst.name.clone();
        }
        match inst.parent {
            Some(p) => format!("{}/{}", self.full_name(p), inst.name),
            None => inst.name.clone(),
        }
    }

    /// Absolute slash-prefixed path, e.g. `/Workspace/Part`; root is `/`.
    pub fn get_path(&self, id: InstanceId) -> String {
        if id == self.root {
            return "/".to_string();
        }
        if !self.instances.contains_key(&id) {
            return String::new();
        }
        format!("/{}", self.full_name(id))
    }

    /// Depth-first list of all descendants, excluding `id` itself.
    pub fn descendants(&self, id: InstanceId) -> Vec<InstanceId> {
        let mut out = Vec::new();
        let Some(inst) = self.instances.get(&id) else {
            return out;
        };
        let mut stack: Vec<InstanceId> = inst.children.iter().rev().copied().collect();
        let mut guard = 0usize;
        let max = self.instances.len() + 1;
        while let Some(cur) = stack.pop() {
            if out.contains(&cur) {
                continue;
            }
            out.push(cur);
            guard += 1;
            if guard > max {
                break;
            }
            if let Some(ci) = self.instances.get(&cur) {
                for c in ci.children.iter().rev() {
                    stack.push(*c);
                }
            }
        }
        out
    }

    pub fn get_service(&self, name: &str) -> Option<InstanceId> {
        self.find_child(self.root, name)
    }

    /// Direct children ids (empty if missing).
    pub fn children_of(&self, id: InstanceId) -> Vec<InstanceId> {
        self.instances
            .get(&id)
            .map(|i| i.children.clone())
            .unwrap_or_default()
    }

    pub fn is_a(&self, id: InstanceId, class_name: &str) -> bool {
        self.instances
            .get(&id)
            .map(|i| crate::classes::is_a_class(&i.class_name, class_name))
            .unwrap_or(false)
    }

    /// Find the first descendant (including `id` if `include_self`) whose
    /// full name equals `path` (slash separated).
    pub fn find_by_path(&self, path: &str) -> Option<InstanceId> {
        let trimmed = path.trim_matches('/');
        if trimmed.is_empty() {
            return Some(self.root);
        }
        let mut cur = self.root;
        for seg in trimmed.split('/') {
            cur = self.find_child(cur, seg)?;
        }
        Some(cur)
    }
}
