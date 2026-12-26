//! UI-agnostic view models for the Explorer tree, Properties inspector, and toolbar actions.

use crate::state::{ActiveTool, EditorState, PlayStatus};
use rbx_core::{InstanceId, Scene, Value};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerNode {
    pub id: InstanceId,
    pub name: String,
    pub class_name: String,
    pub depth: usize,
    pub has_children: bool,
    pub expanded: bool,
    pub selected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ExplorerModel {
    pub nodes: Vec<ExplorerNode>,
}

impl ExplorerModel {
    pub fn from_state(state: &EditorState) -> Self {
        let mut nodes = Vec::new();
        let root = state.scene.root;
        if let Some(inst) = state.scene.get(root) {
            nodes.push(ExplorerNode {
                id: root,
                name: inst.name.clone(),
                class_name: inst.class_name.clone(),
                depth: 0,
                has_children: !inst.children.is_empty(),
                expanded: state.expanded_nodes.contains(&root),
                selected: state.selection.contains(&root),
            });
            if state.expanded_nodes.contains(&root) {
                Self::collect_children(state, root, 1, &mut nodes);
            }
        }
        ExplorerModel { nodes }
    }

    fn collect_children(state: &EditorState, parent: InstanceId, depth: usize, out: &mut Vec<ExplorerNode>) {
        let Some(inst) = state.scene.get(parent) else { return };
        for &child_id in &inst.children {
            let Some(child) = state.scene.get(child_id) else { continue };
            let expanded = state.expanded_nodes.contains(&child_id);
            out.push(ExplorerNode {
                id: child_id,
                name: child.name.clone(),
                class_name: child.class_name.clone(),
                depth,
                has_children: !child.children.is_empty(),
                expanded,
                selected: state.selection.contains(&child_id),
            });
            if expanded && !child.children.is_empty() {
                Self::collect_children(state, child_id, depth + 1, out);
            }
        }
    }

    pub fn visible_ids(&self) -> Vec<InstanceId> {
        self.nodes.iter().map(|n| n.id).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyKind {
    Bool,
    Number,
    String,
    Vector2,
    Vector3,
    Color3,
    Instance,
    Other,
}

impl PropertyKind {
    pub fn from_value(value: &Value) -> Self {
        match value {
            Value::Bool(_) => PropertyKind::Bool,
            Value::Number(_) => PropertyKind::Number,
            Value::String(_) => PropertyKind::String,
            Value::Vector2(_) => PropertyKind::Vector2,
            Value::Vector3(_) => PropertyKind::Vector3,
            Value::Color3(_) => PropertyKind::Color3,
            Value::Instance(_) => PropertyKind::Instance,
            Value::Nil | Value::Array(_) | Value::Map(_) => PropertyKind::Other,
        }
    }

    pub fn type_label(self) -> &'static str {
        match self {
            PropertyKind::Bool => "bool",
            PropertyKind::Number => "number",
            PropertyKind::String => "string",
            PropertyKind::Vector2 => "Vector2",
            PropertyKind::Vector3 => "Vector3",
            PropertyKind::Color3 => "Color3",
            PropertyKind::Instance => "Instance",
            PropertyKind::Other => "complex",
        }
    }

    pub fn is_editable(self) -> bool {
        !matches!(self, PropertyKind::Instance | PropertyKind::Other)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyField {
    pub key: String,
    pub kind: PropertyKind,
    pub editable: bool,
}

impl PropertyField {
    pub fn from_value(key: &str, value: &Value) -> Self {
        let kind = PropertyKind::from_value(value);
        PropertyField {
            key: key.to_string(),
            kind,
            editable: kind.is_editable(),
        }
    }
}

/// Format a property value into an editable string.
pub fn format_property_value(value: &Value) -> String {
    match value {
        Value::Nil => "nil".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => format!("{}", n),
        Value::String(s) => s.clone(),
        Value::Vector2(a) => format!("{}, {}", a[0], a[1]),
        Value::Vector3(a) => format!("{}, {}, {}", a[0], a[1], a[2]),
        Value::Color3(a) => format!("{}, {}, {}", a[0], a[1], a[2]),
        Value::Instance(id) => format!("Instance({})", id),
        Value::Array(items) => format!("Array({} items)", items.len()),
        Value::Map(map) => format!("Map({} entries)", map.len()),
    }
}

fn parse_f32(s: &str) -> Result<f32, String> {
    let trimmed = s.trim();
    trimmed
        .parse::<f32>()
        .map_err(|_| format!("Invalid number: '{}'", trimmed))
}

fn parse_number_list(text: &str, expected: usize) -> Result<Vec<f32>, String> {
    let parts: Vec<&str> = text.split(|c| c == ',' || c == ' ').filter(|s| !s.trim().is_empty()).collect();
    if parts.len() != expected {
        return Err(format!("Expected {} numbers, got {}", expected, parts.len()));
    }
    parts.iter().map(|p| parse_f32(p)).collect()
}

/// Parse user text for a property according to its current kind.
pub fn parse_property_value(kind: PropertyKind, text: &str) -> Result<Value, String> {
    match kind {
        PropertyKind::Bool => {
            let t = text.trim().to_ascii_lowercase();
            match t.as_str() {
                "true" | "1" | "yes" | "on" => Ok(Value::Bool(true)),
                "false" | "0" | "no" | "off" => Ok(Value::Bool(false)),
                _ => Err(format!("Invalid boolean: '{}'", text.trim())),
            }
        }
        PropertyKind::Number => {
            let n = text
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("Invalid number: '{}'", text.trim()))?;
            Ok(Value::Number(n))
        }
        PropertyKind::String => Ok(Value::String(text.to_string())),
        PropertyKind::Vector2 => {
            let n = parse_number_list(text, 2)?;
            Ok(Value::Vector2([n[0], n[1]]))
        }
        PropertyKind::Vector3 => {
            let n = parse_number_list(text, 3)?;
            Ok(Value::Vector3([n[0], n[1], n[2]]))
        }
        PropertyKind::Color3 => {
            let n = parse_number_list(text, 3)?;
            Ok(Value::Color3([n[0], n[1], n[2]]))
        }
        PropertyKind::Instance | PropertyKind::Other => {
            Err("This property is read-only".to_string())
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PropertiesModel {
    pub instance: Option<InstanceId>,
    pub full_name: String,
    pub class_name: String,
    pub name: String,
    pub fields: Vec<PropertyField>,
    pub values: Vec<Value>,
}

impl PropertiesModel {
    pub fn from_state(state: &EditorState) -> Self {
        let Some(id) = state.primary_selection else {
            return Self::default();
        };
        let Some(inst) = state.scene.get(id) else {
            return Self::default();
        };
        let mut fields = Vec::new();
        let mut values = Vec::new();
        for (k, v) in &inst.properties {
            fields.push(PropertyField::from_value(k, v));
            values.push(v.clone());
        }
        PropertiesModel {
            instance: Some(id),
            full_name: state.scene.full_name(id),
            class_name: inst.class_name.clone(),
            name: inst.name.clone(),
            fields,
            values,
        }
    }
}

/// Actions the desktop toolbar can request; keeps GUI code thin and testable.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolbarAction {
    New,
    Open(PathBuf),
    Save,
    SaveAs(PathBuf),
    Undo,
    Redo,
    Play,
    Pause,
    Resume,
    Stop,
    SetTool(ActiveTool),
    DeleteSelected,
    RunScript,
}

pub fn apply_toolbar_action(state: &mut EditorState, action: ToolbarAction) -> Result<(), String> {
    match action {
        ToolbarAction::New => {
            state.new_place();
            Ok(())
        }
        ToolbarAction::Open(path) => state.open_place(&path),
        ToolbarAction::Save => match state.current_file.clone() {
            Some(path) => state.save_place(&path),
            None => Err("No file path set; use Save As".to_string()),
        },
        ToolbarAction::SaveAs(path) => state.save_place(&path),
        ToolbarAction::Undo => {
            if !state.undo() {
                return Err("Nothing to undo".to_string());
            }
            Ok(())
        }
        ToolbarAction::Redo => {
            if !state.redo() {
                return Err("Nothing to redo".to_string());
            }
            Ok(())
        }
        ToolbarAction::Play => {
            state.playtest_start();
            Ok(())
        }
        ToolbarAction::Pause => {
            state.playtest_pause();
            Ok(())
        }
        ToolbarAction::Resume => {
            if state.play_status == PlayStatus::Paused {
                state.playtest_start();
            }
            Ok(())
        }
        ToolbarAction::Stop => {
            state.playtest_stop();
            Ok(())
        }
        ToolbarAction::SetTool(tool) => {
            state.active_tool = tool;
            Ok(())
        }
        ToolbarAction::DeleteSelected => {
            state.delete_selected_cmd();
            Ok(())
        }
        ToolbarAction::RunScript => {
            state.run_script();
            Ok(())
        }
    }
}

/// Validate that a parent candidate can accept `child` (not itself or its descendant).
pub fn can_reparent(scene: &Scene, child: InstanceId, new_parent: InstanceId) -> bool {
    if child == new_parent {
        return false;
    }
    !scene.descendants(child).contains(&new_parent) && scene.get(new_parent).is_some()
}
