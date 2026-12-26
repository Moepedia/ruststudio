//! Studio system-menu schema (`SystemMenu.xml`, `StartPageSystemMenu.xml`).
//!
//! The bundled `data/menu_schema.json` was generated from the local Roblox
//! Studio package's menu XML files for interoperability/parity testing.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::reflection::ReflectError;

fn is_false(b: &bool) -> bool {
    !*b
}

/// A node inside a menu hierarchy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MenuNode {
    Action { name: String },
    SubMenu { menu: Box<MenuInfo> },
    Separator,
    ActionGroup { items: Vec<MenuNode> },
    Expansion { name: String },
}

/// A menu or submenu with its children.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuInfo {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fflag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_if: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled_if: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub internal: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub debug_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<MenuNode>,
}

/// A flat record of a menu action, including its hierarchy path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuAction {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fflag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub internal: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub windows_only: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub debug_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled_if: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_if: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Parsed Studio menu bars and flattened actions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MenuSchema {
    #[serde(default)]
    pub menus: Vec<MenuInfo>,
    #[serde(default)]
    pub actions: Vec<MenuAction>,
}

impl MenuSchema {
    /// Parse a single menu XML document (e.g. `SystemMenu.xml`).
    pub fn from_xml(xml: &str) -> Result<Self, ReflectError> {
        Self::from_xml_documents(&[(None, xml)])
    }

    /// Parse one or more menu XML documents and merge them in order.
    pub fn from_xml_documents(docs: &[(Option<&str>, &str)]) -> Result<Self, ReflectError> {
        let mut schema = MenuSchema::default();
        for (source, xml) in docs {
            let doc = roxmltree::Document::parse(xml)?;
            let root = doc.root_element();
            let source = source.map(|s| s.to_string());
            for child in root.children().filter(|n| n.is_element()) {
                if child.tag_name().name() == "Menu" {
                    let menu = parse_menu(child, source.clone(), &[], &mut schema);
                    schema.menus.push(menu);
                }
            }
        }
        Ok(schema)
    }

    /// Parse the compact JSON schema.
    pub fn from_json(json: &str) -> Result<Self, ReflectError> {
        Ok(serde_json::from_str(json)?)
    }

    /// Serialize as compact deterministic JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("menu schema serializes")
    }

    /// Load the schema embedded in this crate.
    pub fn load_bundled() -> &'static MenuSchema {
        static BUNDLED: OnceLock<MenuSchema> = OnceLock::new();
        BUNDLED.get_or_init(|| {
            MenuSchema::from_json(include_str!("../data/menu_schema.json"))
                .expect("bundled menu schema must be valid")
        })
    }

    /// Top-level menus (from SystemMenu.xml then StartPageSystemMenu.xml).
    pub fn menus(&self) -> &[MenuInfo] {
        &self.menus
    }

    /// Flattened actions in document order.
    pub fn actions(&self) -> &[MenuAction] {
        &self.actions
    }

    /// Resolve an action by exact name, friendly alias, or case-insensitive
    /// substring.  Friendly aliases cover the editor's dock/play actions, e.g.
    /// `"Explorer"` -> `toggleObjectExplorerDockAction`, `"Play"` ->
    /// `simulationPlayAction`.
    pub fn find_action(&self, name: &str) -> Option<&MenuAction> {
        let query = name.trim();
        if query.is_empty() {
            return None;
        }
        if let Some(action) = self.actions.iter().find(|a| a.name == query) {
            return Some(action);
        }
        let lower = query.to_ascii_lowercase();
        if let Some(action) = self
            .actions
            .iter()
            .find(|a| a.name.to_ascii_lowercase() == lower)
        {
            return Some(action);
        }
        let alias = match lower.as_str() {
            "explorer" | "object explorer" | "object browser" => "toggleObjectExplorerDockAction",
            "properties" | "property" => "togglePropertiesDockAction",
            "output" => "toggleOutputWindowDockAction",
            "toolbox" => "luaToolboxAction",
            "play" | "playtest" => "simulationPlayAction",
            "run" => "simulationRunAction",
            "stop" => "simulationResetAction",
            "command bar" => "viewCommandBarAction",
            _ => "",
        };
        if !alias.is_empty() {
            if let Some(action) = self.actions.iter().find(|a| a.name == alias) {
                return Some(action);
            }
        }
        self.actions
            .iter()
            .find(|a| a.name.to_ascii_lowercase().contains(&lower))
    }

    /// Find a top-level menu by name (e.g. `"File"`, `"Window"`).
    pub fn menu(&self, name: &str) -> Option<&MenuInfo> {
        self.menus.iter().find(|m| m.name == name)
    }
}

fn attr(node: roxmltree::Node<'_, '_>, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|n| node.attribute(*n))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn attr_bool(node: roxmltree::Node<'_, '_>, names: &[&str]) -> bool {
    attr(node, names)
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
        .unwrap_or(false)
}

fn parse_menu(
    node: roxmltree::Node<'_, '_>,
    source: Option<String>,
    parent_path: &[String],
    schema: &mut MenuSchema,
) -> MenuInfo {
    let name = attr(node, &["name"]).unwrap_or_default();
    let mut path = parent_path.to_vec();
    path.push(name.clone());
    let menu = MenuInfo {
        name: name.clone(),
        text: attr(node, &["text", "title"]),
        tooltip: attr(node, &["toolTip", "tooltip", "toolTipText"]),
        fflag: attr(node, &["fflag", "FFlag"]),
        visible_if: attr(node, &["isVisibleIf", "visibleIf"]),
        enabled_if: attr(node, &["isEnabledIf", "enabledIf"]),
        internal: attr_bool(node, &["internal"]),
        debug_only: attr_bool(node, &["debugOnly"]),
        source: source.clone(),
        items: parse_children(node, source, &path, &name, schema),
    };
    menu
}

fn parse_children(
    node: roxmltree::Node<'_, '_>,
    source: Option<String>,
    path: &[String],
    top_menu: &str,
    schema: &mut MenuSchema,
) -> Vec<MenuNode> {
    let mut items = Vec::new();
    for child in node.children().filter(|n| n.is_element()) {
        match child.tag_name().name() {
            "Action" => {
                let Some(name) = attr(child, &["name"]) else {
                    continue;
                };
                schema.actions.push(MenuAction {
                    name: name.clone(),
                    text: attr(child, &["text", "title"]),
                    tooltip: attr(child, &["toolTip", "tooltip", "toolTipText"]),
                    shortcut: attr(
                        child,
                        &["shortcut", "shortcutKey", "keySequence", "accelerator"],
                    ),
                    fflag: attr(child, &["fflag", "FFlag"]),
                    menu: Some(top_menu.to_string()),
                    path: path.to_vec(),
                    internal: attr_bool(child, &["internal"]),
                    windows_only: attr_bool(child, &["isWindowsOnly", "windowsOnly"]),
                    debug_only: attr_bool(child, &["debugOnly"]),
                    enabled_if: attr(child, &["isEnabledIf", "enabledIf"]),
                    visible_if: attr(child, &["isVisibleIf", "visibleIf"]),
                    source: source.clone(),
                });
                items.push(MenuNode::Action { name });
            }
            "SubMenu" | "Menu" => {
                let menu = parse_menu(child, source.clone(), path, schema);
                items.push(MenuNode::SubMenu {
                    menu: Box::new(menu),
                });
            }
            "Separator" => items.push(MenuNode::Separator),
            "ActionGroup" => {
                let group = parse_children(child, source.clone(), path, top_menu, schema);
                items.push(MenuNode::ActionGroup { items: group });
            }
            "Expansion" => {
                if let Some(name) = attr(child, &["name"]) {
                    items.push(MenuNode::Expansion { name });
                }
            }
            _ => {}
        }
    }
    items
}
