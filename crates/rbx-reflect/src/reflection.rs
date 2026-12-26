//! Roblox Studio reflection metadata (`ReflectionMetadata.xml`) model.
//!
//! The bundled schema in `data/reflection_schema.json` was generated from the
//! local Roblox Studio package's `ReflectionMetadata.xml` for interoperability
//! and clean-room metadata use.  The XML only carries display/override data
//! (no superclass or datatype fields), so superclasses are enriched from
//! `rbx-core`'s class hierarchy and datatypes are inferred best-effort for
//! common properties.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use rbx_core::datatypes::{cframe_to_value, udim2_to_value, CFrame, UDim2};
use rbx_core::Value;

/// Errors produced while parsing reflection metadata or menu schemas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReflectError {
    Xml(String),
    Json(String),
    InvalidData(String),
}

impl fmt::Display for ReflectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReflectError::Xml(e) => write!(f, "reflection XML error: {e}"),
            ReflectError::Json(e) => write!(f, "reflection JSON error: {e}"),
            ReflectError::InvalidData(e) => write!(f, "invalid reflection data: {e}"),
        }
    }
}

impl std::error::Error for ReflectError {}

impl From<roxmltree::Error> for ReflectError {
    fn from(e: roxmltree::Error) -> Self {
        ReflectError::Xml(e.to_string())
    }
}

impl From<serde_json::Error> for ReflectError {
    fn from(e: serde_json::Error) -> Self {
        ReflectError::Json(e.to_string())
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// The kind of a reflected member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberType {
    Property,
    Function,
    Event,
    Callback,
    YieldFunction,
    Unknown,
}

impl MemberType {
    /// Human-readable member type name (matches Roblox's terminology).
    pub fn as_str(self) -> &'static str {
        match self {
            MemberType::Property => "Property",
            MemberType::Function => "Function",
            MemberType::Event => "Event",
            MemberType::Callback => "Callback",
            MemberType::YieldFunction => "YieldFunction",
            MemberType::Unknown => "Unknown",
        }
    }

    fn from_container(class_name: &str) -> Option<MemberType> {
        match class_name {
            "ReflectionMetadataProperties" => Some(MemberType::Property),
            "ReflectionMetadataFunctions" => Some(MemberType::Function),
            "ReflectionMetadataEvents" => Some(MemberType::Event),
            "ReflectionMetadataCallbacks" => Some(MemberType::Callback),
            "ReflectionMetadataYieldFunctions" => Some(MemberType::YieldFunction),
            _ => None,
        }
    }
}

impl fmt::Display for MemberType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A single member (property, function, event, callback, yield function).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemberInfo {
    pub name: String,
    pub member_type: MemberType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub read_only: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub not_scriptable: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub server_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_context: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fflag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slider_scaling: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property_order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_num_ticks: Option<f64>,
    /// True for built-in members synthesized by this crate (not in the XML).
    #[serde(default, skip_serializing_if = "is_false")]
    pub synthetic: bool,
}

impl MemberInfo {
    /// True if this is a property member.
    pub fn is_property(&self) -> bool {
        self.member_type == MemberType::Property
    }
}

/// A reflected class and its directly declared members.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassInfo {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub superclass: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<MemberInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explorer_order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explorer_image_index: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_visibility: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fflag: Option<String>,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub browsable: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insertable: Option<bool>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

fn default_true() -> bool {
    true
}
fn is_true(b: &bool) -> bool {
    *b
}

impl ClassInfo {
    /// Find a directly declared member by name (case-sensitive).
    pub fn member(&self, name: &str) -> Option<&MemberInfo> {
        self.members.iter().find(|m| m.name == name)
    }

    /// Properties directly declared on this class.
    pub fn properties(&self) -> impl Iterator<Item = &MemberInfo> {
        self.members.iter().filter(|m| m.member_type == MemberType::Property)
    }
}

/// A reflected enum item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnumItemInfo {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fflag: Option<String>,
}

/// A reflected enum and its items.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnumInfo {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<EnumItemInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deprecated: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

/// A search hit returned by [`ReflectionDatabase::search`].
#[derive(Clone, Debug, PartialEq)]
pub enum SearchHit<'a> {
    Class(&'a ClassInfo),
    Member {
        class: &'a str,
        member: &'a MemberInfo,
    },
    Enum(&'a EnumInfo),
    EnumItem {
        enum_name: &'a str,
        item: &'a EnumItemInfo,
    },
}

/// Owned reflection database for classes, enums and enum items.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReflectionDatabase {
    #[serde(default)]
    pub classes: Vec<ClassInfo>,
    #[serde(default)]
    pub enums: Vec<EnumInfo>,
}

impl ReflectionDatabase {
    /// Parse a `ReflectionMetadata.xml` document.
    pub fn from_xml(xml: &str) -> Result<Self, ReflectError> {
        let doc = roxmltree::Document::parse(xml)?;
        let root = doc.root_element();
        let mut classes = Vec::new();
        let mut enums = Vec::new();

        for node in root.descendants().filter(|n| n.is_element()) {
            if node.tag_name().name() != "Item" {
                continue;
            }
            match node.attribute("class") {
                Some("ReflectionMetadataClass") => classes.push(parse_class(node)?),
                Some("ReflectionMetadataEnum") => enums.push(parse_enum(node)?),
                _ => {}
            }
        }

        // The XML does not include class hierarchy; enrich from rbx-core's
        // known hierarchy where available.
        for class in &mut classes {
            if class.superclass.is_none() {
                class.superclass = rbx_core::class_parent(&class.name).map(|p| p.to_string());
            }
        }

        // Roblox's engine reflection exposes `Instance.Name` even though the
        // display-override XML omits it.  Synthesize it so Object Browser /
        // Properties / autocomplete see the universal property.
        if let Some(instance) = classes.iter_mut().find(|c| c.name == "Instance") {
            if !instance
                .members
                .iter()
                .any(|m| m.name == "Name" && m.member_type == MemberType::Property)
            {
                instance.members.insert(
                    0,
                    MemberInfo {
                        name: "Name".to_string(),
                        member_type: MemberType::Property,
                        value_type: Some("string".to_string()),
                        tags: Vec::new(),
                        category: None,
                        description: Some(
                            "A non-unique identifier of the object, shared across its siblings."
                                .to_string(),
                        ),
                        read_only: false,
                        deprecated: false,
                        hidden: false,
                        not_scriptable: false,
                        server_only: false,
                        script_context: None,
                        fflag: None,
                        constraint: None,
                        slider_scaling: None,
                        property_order: None,
                        ui_min: None,
                        ui_max: None,
                        ui_num_ticks: None,
                        synthetic: true,
                    },
                );
            }
        }

        Ok(Self { classes, enums })
    }

    /// Parse the compact JSON representation of a reflection database.
    pub fn from_json(json: &str) -> Result<Self, ReflectError> {
        let mut db: ReflectionDatabase = serde_json::from_str(json)?;
        // Make sure superclasses are still available if a hand-written JSON
        // file omitted them.
        for class in &mut db.classes {
            if class.superclass.is_none() {
                class.superclass = rbx_core::class_parent(&class.name).map(|p| p.to_string());
            }
        }
        Ok(db)
    }

    /// Serialize this database as compact deterministic JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("reflection database serializes")
    }

    /// Load the schema embedded in this crate (parsed once via `OnceLock`).
    pub fn load_bundled() -> &'static ReflectionDatabase {
        static BUNDLED: OnceLock<ReflectionDatabase> = OnceLock::new();
        BUNDLED.get_or_init(|| {
            ReflectionDatabase::from_json(include_str!("../data/reflection_schema.json"))
                .expect("bundled reflection schema must be valid")
        })
    }

    /// All reflected classes, in metadata order.
    pub fn classes(&self) -> &[ClassInfo] {
        &self.classes
    }

    /// Look up a class by exact name.
    pub fn class(&self, name: &str) -> Option<&ClassInfo> {
        self.classes.iter().find(|c| c.name == name)
    }

    /// All reflected enums, in metadata order.
    pub fn enums(&self) -> &[EnumInfo] {
        &self.enums
    }

    /// Look up an enum by exact name.
    pub fn enum_(&self, name: &str) -> Option<&EnumInfo> {
        self.enums.iter().find(|e| e.name == name)
    }

    /// Look up an enum item by enum name and item name.
    pub fn enum_item(&self, enum_name: &str, item_name: &str) -> Option<&EnumItemInfo> {
        self.enum_(enum_name)
            .and_then(|e| e.items.iter().find(|i| i.name == item_name))
    }

    /// Collect all members available on `class_name`: own members first, then
    /// each superclass in order, de-duplicating by `(kind, name)` so subclass
    /// declarations win.  Cycle-safe.
    pub fn inherited_members<'a>(&'a self, class_name: &str) -> Vec<&'a MemberInfo> {
        let mut out = Vec::new();
        let mut seen_classes: HashSet<&str> = HashSet::new();
        let mut seen_members: HashSet<(MemberType, &str)> = HashSet::new();
        let mut current = Some(class_name);

        while let Some(name) = current {
            if !seen_classes.insert(name) {
                break;
            }
            let Some(class) = self.class(name) else {
                break;
            };
            for member in &class.members {
                if seen_members.insert((member.member_type, member.name.as_str())) {
                    out.push(member);
                }
            }
            current = class.superclass.as_deref();
        }
        out
    }

    /// Find a member on a class or any ancestor.
    pub fn find_member(&self, class_name: &str, member_name: &str) -> Option<&MemberInfo> {
        self.inherited_members(class_name)
            .into_iter()
            .find(|m| m.name == member_name)
    }

    /// True if `class_name` is `ancestor` or derives from it.  Cycle-safe.
    pub fn is_a(&self, class_name: &str, ancestor: &str) -> bool {
        if class_name == ancestor {
            return true;
        }
        let mut seen: HashSet<&str> = HashSet::new();
        let mut current = Some(class_name);
        while let Some(name) = current {
            if !seen.insert(name) {
                break;
            }
            let Some(class) = self.class(name) else {
                break;
            };
            if class.superclass.as_deref() == Some(ancestor) {
                return true;
            }
            current = class.superclass.as_deref();
        }
        // Fall back to rbx-core for classes missing from the XML metadata.
        if self.class(class_name).is_none() {
            return rbx_core::is_a_class(class_name, ancestor);
        }
        false
    }

    /// All class names, sorted (including metadata duplicates).
    pub fn all_class_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.classes.iter().map(|c| c.name.as_str()).collect();
        names.sort_unstable();
        names
    }

    /// Case-insensitive substring search across declared members.
    /// Returns `(class_name, member)` pairs in metadata order.
    pub fn find_members<'a>(&'a self, query: &str) -> Vec<(&'a str, &'a MemberInfo)> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut seen: HashSet<(&str, MemberType, &str)> = HashSet::new();
        for class in &self.classes {
            for member in &class.members {
                if member.name.to_lowercase().contains(&q)
                    && seen.insert((class.name.as_str(), member.member_type, member.name.as_str()))
                {
                    out.push((class.name.as_str(), member));
                }
            }
        }
        out
    }

    /// Alias for [`ReflectionDatabase::find_members`].
    pub fn search_members<'a>(&'a self, query: &str) -> Vec<(&'a str, &'a MemberInfo)> {
        self.find_members(query)
    }

    /// Broad case-insensitive search over classes, members, enums and items.
    pub fn search<'a>(&'a self, query: &str) -> Vec<SearchHit<'a>> {
        let q = query.trim().to_lowercase();
        let mut hits = Vec::new();
        if q.is_empty() {
            return hits;
        }
        for class in &self.classes {
            if class.name.to_lowercase().contains(&q) {
                hits.push(SearchHit::Class(class));
            }
        }
        for (class, member) in self.find_members(query) {
            hits.push(SearchHit::Member { class, member });
        }
        for en in &self.enums {
            if en.name.to_lowercase().contains(&q) {
                hits.push(SearchHit::Enum(en));
            }
            for item in &en.items {
                if item.name.to_lowercase().contains(&q) {
                    hits.push(SearchHit::EnumItem {
                        enum_name: en.name.as_str(),
                        item,
                    });
                }
            }
        }
        hits
    }

    /// Number of reflected class entries.
    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    /// Number of reflected enums.
    pub fn enum_count(&self) -> usize {
        self.enums.len()
    }

    /// Number of reflected enum items across all enums.
    pub fn enum_item_count(&self) -> usize {
        self.enums.iter().map(|e| e.items.len()).sum()
    }

    /// Number of metadata-defined members (synthesized built-ins excluded).
    pub fn member_count(&self) -> usize {
        self.classes
            .iter()
            .flat_map(|c| c.members.iter())
            .filter(|m| !m.synthetic)
            .count()
    }

    /// Best-effort default properties for `class_name`: rbx-core's hand-written
    /// defaults plus typed placeholders for every metadata property visible on
    /// the class (own and inherited) that rbx-core doesn't already know.
    pub fn default_properties_for(&self, class_name: &str) -> BTreeMap<String, Value> {
        let mut props = rbx_core::default_properties(class_name);
        for member in self.inherited_members(class_name) {
            if member.member_type != MemberType::Property {
                continue;
            }
            if props.contains_key(&member.name) {
                continue;
            }
            props.insert(member.name.clone(), placeholder_value(member.value_type.as_deref()));
        }
        props
    }

    /// [`ReflectionDatabase::is_a`] convenience wrapper.
    pub fn class_is_a(&self, class_name: &str, ancestor: &str) -> bool {
        self.is_a(class_name, ancestor)
    }
}

/// Best-effort mapping from metadata data type names to `rbx-core` values.
pub fn placeholder_value(value_type: Option<&str>) -> Value {
    let ty = value_type.unwrap_or("").trim();
    let lower = ty.to_ascii_lowercase();
    match lower.as_str() {
        "" => Value::Nil,
        "bool" | "boolean" => Value::Bool(false),
        "int" | "int32" | "int64" | "float" | "double" | "number" => Value::Number(0.0),
        "string" | "content" | "binarystring" | "token" => Value::String(String::new()),
        "vector2" => Value::Vector2([0.0, 0.0]),
        "vector3" => Value::Vector3([0.0, 0.0, 0.0]),
        "color3" | "color3uint8" => Value::Color3([0.5, 0.5, 0.5]),
        "cframe" => cframe_to_value(CFrame::identity()),
        "udim2" => udim2_to_value(UDim2::new(0.0, 0, 0.0, 0)),
        "font" => Value::String("SourceSans".to_string()),
        _ if lower.starts_with("enum") => Value::Number(0.0),
        _ => Value::Nil,
    }
}

/// Free-function form of [`ReflectionDatabase::default_properties_for`] using
/// the bundled database.
pub fn default_properties_for(class_name: &str) -> BTreeMap<String, Value> {
    ReflectionDatabase::load_bundled().default_properties_for(class_name)
}

/// Free-function form of [`ReflectionDatabase::is_a`] using the bundled DB.
pub fn class_is_a(class_name: &str, ancestor: &str) -> bool {
    ReflectionDatabase::load_bundled().is_a(class_name, ancestor)
}

// ---------------------------------------------------------------------------
// XML parsing helpers
// ---------------------------------------------------------------------------

fn props_of(node: roxmltree::Node<'_, '_>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() != "Properties" {
            continue;
        }
        for prop in child.children().filter(|n| n.is_element()) {
            let key = prop
                .attribute("name")
                .map(str::to_string)
                .unwrap_or_else(|| prop.tag_name().name().to_string());
            let value = prop.text().unwrap_or("").trim().to_string();
            out.insert(key, value);
        }
    }
    out
}

fn get_owned<'a>(props: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    props.get(key).map(|s| s.as_str()).filter(|s| !s.is_empty())
}

fn prop_bool(props: &BTreeMap<String, String>, key: &str) -> Option<bool> {
    props.get(key).map(|value| match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => true,
        "false" | "0" | "no" => false,
        _ => !value.trim().is_empty(),
    })
}

fn prop_i32(props: &BTreeMap<String, String>, key: &str) -> Option<i32> {
    get_owned(props, key).and_then(|v| v.trim().parse::<i32>().ok())
}

fn prop_f64(props: &BTreeMap<String, String>, key: &str) -> Option<f64> {
    get_owned(props, key).and_then(|v| v.trim().parse::<f64>().ok())
}

fn parse_tags(props: &BTreeMap<String, String>) -> Vec<String> {
    let raw = get_owned(props, "Tags").or_else(|| get_owned(props, "Tag"));
    match raw {
        Some(s) => s
            .split(|c| c == ',' || c == ';' || c == '|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        None => Vec::new(),
    }
}

fn normalized_tag(tag: &str) -> String {
    tag.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn has_tag(tags: &[String], candidates: &[&str]) -> bool {
    tags.iter().any(|t| {
        let n = normalized_tag(t);
        candidates.iter().any(|c| normalized_tag(c) == n)
    })
}

fn parse_member(
    node: roxmltree::Node<'_, '_>,
    member_type: MemberType,
    owner_class: &str,
) -> Result<MemberInfo, ReflectError> {
    let props = props_of(node);
    let name = get_owned(&props, "Name")
        .ok_or_else(|| ReflectError::InvalidData("member is missing Name".to_string()))?
        .to_string();
    let tags = parse_tags(&props);
    let member_type = if member_type == MemberType::Unknown {
        infer_member_type(&name)
    } else {
        member_type
    };

    let editing_disabled = prop_bool(&props, "EditingDisabled").unwrap_or(false);
    let explicit_read_only = prop_bool(&props, "ReadOnly")
        .or_else(|| prop_bool(&props, "WriteOnly").map(|_| false))
        .unwrap_or(false);
    let read_only = explicit_read_only
        || editing_disabled
        || has_tag(&tags, &["ReadOnly", "NotEditable", "EditingDisabled"]);
    let deprecated =
        prop_bool(&props, "Deprecated").unwrap_or(false) || has_tag(&tags, &["Deprecated"]);
    let browsable = prop_bool(&props, "Browsable").unwrap_or(true);
    let hidden = !browsable || has_tag(&tags, &["Hidden"]);
    let script_context = get_owned(&props, "ScriptContext").map(str::to_string);
    let not_scriptable = prop_bool(&props, "NotScriptable")
        .or_else(|| prop_bool(&props, "ScriptingDisabled"))
        .unwrap_or(false)
        || has_tag(&tags, &["NotScriptable", "ScriptingDisabled", "NotScriptableProperty"]);
    let server_only =
        prop_bool(&props, "ServerOnly").unwrap_or(false) || has_tag(&tags, &["ServerOnly", "Server"]);
    let explicit_type = ["ValueType", "Datatype", "DataType", "Type"]
        .iter()
        .find_map(|k| get_owned(&props, k))
        .map(str::to_string);
    let value_type = explicit_type.or_else(|| infer_value_type(&name, owner_class, member_type));

    Ok(MemberInfo {
        name,
        member_type,
        value_type,
        tags,
        category: get_owned(&props, "Category").map(str::to_string),
        description: get_owned(&props, "Description")
            .or_else(|| get_owned(&props, "summary"))
            .map(str::to_string),
        read_only,
        deprecated,
        hidden,
        not_scriptable,
        server_only,
        script_context,
        fflag: get_owned(&props, "FFlag").map(str::to_string),
        constraint: get_owned(&props, "Constraint").map(str::to_string),
        slider_scaling: get_owned(&props, "SliderScaling").map(str::to_string),
        property_order: prop_i32(&props, "PropertyOrder"),
        ui_min: prop_f64(&props, "UIMinimum"),
        ui_max: prop_f64(&props, "UIMaximum"),
        ui_num_ticks: prop_f64(&props, "UINumTicks"),
        synthetic: false,
    })
}

fn infer_member_type(name: &str) -> MemberType {
    const FUNCTION_PREFIXES: &[&str] = &[
        "Get", "Set", "Find", "Is", "Make", "Move", "Load", "Save", "Break", "Create", "Destroy",
        "Remove", "Clear", "Clone", "Wait", "Invoke", "Fire", "Bind", "Unbind", "Add", "Insert",
        "Take", "Replace", "Reset", "Update", "Pivot", "Tween", "Translate",
    ];
    if FUNCTION_PREFIXES.iter().any(|p| name.starts_with(p)) {
        MemberType::Function
    } else {
        MemberType::Property
    }
}

fn parse_class(node: roxmltree::Node<'_, '_>) -> Result<ClassInfo, ReflectError> {
    let props = props_of(node);
    let name = get_owned(&props, "Name")
        .ok_or_else(|| ReflectError::InvalidData("class is missing Name".to_string()))?
        .to_string();
    let tags = parse_tags(&props);
    let browsable = prop_bool(&props, "Browsable").unwrap_or(true);
    let deprecated =
        prop_bool(&props, "Deprecated").unwrap_or(false) || has_tag(&tags, &["Deprecated"]);
    let hidden = !browsable || has_tag(&tags, &["Hidden"]);
    let preferred_parent = get_owned(&props, "PreferredParent")
        .or_else(|| get_owned(&props, "PrefferedParent"))
        .or_else(|| get_owned(&props, "PreferredParents"))
        .map(str::to_string);

    let mut members = Vec::new();
    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() != "Item" {
            continue;
        }
        match child.attribute("class") {
            Some("ReflectionMetadataMember") => {
                members.push(parse_member(child, MemberType::Unknown, &name)?);
            }
            Some(container) => {
                if let Some(member_type) = MemberType::from_container(container) {
                    parse_member_container(child, member_type, &name, &mut members)?;
                }
            }
            None => {}
        }
    }

    Ok(ClassInfo {
        superclass: rbx_core::class_parent(&name).map(|p| p.to_string()),
        name,
        category: get_owned(&props, "ClassCategory").map(str::to_string),
        description: get_owned(&props, "summary")
            .or_else(|| get_owned(&props, "Description"))
            .map(str::to_string),
        tags,
        members,
        explorer_order: prop_i32(&props, "ExplorerOrder"),
        explorer_image_index: prop_i32(&props, "ExplorerImageIndex"),
        preferred_parent,
        service_visibility: get_owned(&props, "ServiceVisibility").map(str::to_string),
        fflag: get_owned(&props, "FFlag").map(str::to_string),
        browsable,
        deprecated,
        insertable: prop_bool(&props, "Insertable"),
        hidden,
    })
}

fn parse_member_container(
    node: roxmltree::Node<'_, '_>,
    member_type: MemberType,
    owner_class: &str,
    members: &mut Vec<MemberInfo>,
) -> Result<(), ReflectError> {
    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() != "Item" {
            continue;
        }
        match child.attribute("class") {
            Some("ReflectionMetadataMember") => {
                members.push(parse_member(child, member_type, owner_class)?);
            }
            Some(nested) => {
                if let Some(nested_type) = MemberType::from_container(nested) {
                    parse_member_container(child, nested_type, owner_class, members)?;
                }
            }
            None => {}
        }
    }
    Ok(())
}

fn parse_enum(node: roxmltree::Node<'_, '_>) -> Result<EnumInfo, ReflectError> {
    let props = props_of(node);
    let name = get_owned(&props, "Name")
        .ok_or_else(|| ReflectError::InvalidData("enum is missing Name".to_string()))?
        .to_string();
    let tags = parse_tags(&props);
    let deprecated =
        prop_bool(&props, "Deprecated").unwrap_or(false) || has_tag(&tags, &["Deprecated"]);
    let browsable = prop_bool(&props, "Browsable").unwrap_or(true);
    let hidden = !browsable || has_tag(&tags, &["Hidden"]);

    let mut items = Vec::new();
    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() != "Item"
            || child.attribute("class") != Some("ReflectionMetadataEnumItem")
        {
            continue;
        }
        let item_props = props_of(child);
        let Some(item_name) = get_owned(&item_props, "Name") else {
            continue;
        };
        let item_tags = parse_tags(&item_props);
        let item_deprecated = prop_bool(&item_props, "Deprecated").unwrap_or(false)
            || has_tag(&item_tags, &["Deprecated"]);
        let item_browsable = prop_bool(&item_props, "Browsable").unwrap_or(true);
        let item_hidden = !item_browsable || has_tag(&item_tags, &["Hidden"]);
        let value = get_owned(&item_props, "Value")
            .or_else(|| get_owned(&item_props, "EnumValue"))
            .or_else(|| get_owned(&item_props, "IntValue"))
            .or_else(|| child.attribute("value"))
            .and_then(|v| v.trim().parse::<i64>().ok());
        items.push(EnumItemInfo {
            name: item_name.to_string(),
            value,
            tags: item_tags,
            description: get_owned(&item_props, "Description")
                .or_else(|| get_owned(&item_props, "summary"))
                .map(str::to_string),
            deprecated: item_deprecated,
            hidden: item_hidden,
            fflag: get_owned(&item_props, "FFlag").map(str::to_string),
        });
    }

    Ok(EnumInfo {
        name,
        items,
        description: get_owned(&props, "summary")
            .or_else(|| get_owned(&props, "Description"))
            .map(str::to_string),
        tags,
        deprecated,
        hidden,
    })
}

fn is_gui_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "GuiObject"
            | "GuiBase2d"
            | "Frame"
            | "ScrollingFrame"
            | "TextLabel"
            | "TextButton"
            | "TextBox"
            | "ImageLabel"
            | "ImageButton"
            | "ViewportFrame"
            | "VideoFrame"
            | "CanvasGroup"
    )
}

fn infer_value_type(name: &str, owner_class: &str, member_type: MemberType) -> Option<String> {
    if member_type != MemberType::Property {
        return None;
    }

    let ty = match name {
        // Simple primitives
        "Name" | "ClassName" | "Source" | "Text" | "PlaceholderText" => "string",
        "Image" | "Texture" | "TextureID" | "MeshId" | "SoundId" => "Content",
        "Archivable" | "Anchored" | "CanCollide" | "CanQuery" | "CanTouch" | "CastShadow"
        | "Massless" | "Locked" | "Disabled" | "Enabled" | "Visible" | "Active" | "AutoRotate"
        | "ClipsDescendants" | "Draggable" | "ResetOnSpawn" | "IgnoreGuiInset" | "AlwaysOnTop"
        | "TextScaled" | "TextWrapped" | "ClearTextOnFocus" | "Looped" | "Playing"
        | "GlobalShadows" | "StreamingEnabled" | "Neutral" | "AutoAssignable"
        | "CharacterAutoLoads" | "PGSPhysicsSolverEnabled" | "Interactable" => "bool",
        "Transparency" | "Reflectance" | "Elasticity" | "Friction" | "RootPriority"
        | "BackgroundTransparency" | "BorderSizePixel" | "Rotation" | "ZIndex" | "LayoutOrder"
        | "TextSize" | "TextTransparency" | "ImageTransparency" | "ScrollBarThickness"
        | "Brightness" | "Range" | "Angle" | "Volume" | "PlaybackSpeed" | "Rate" | "Lifetime"
        | "Speed" | "Health" | "MaxHealth" | "WalkSpeed" | "JumpPower" | "JumpHeight"
        | "HipHeight" | "FieldOfView" | "Gravity" | "FallenPartsDestroyHeight" | "ClockTime"
        | "GeographicLatitude" | "FogEnd" | "FogStart" | "RespawnTime" | "WaterTransparency"
        | "SelectionOrder" | "StudsPerTileU" | "StudsPerTileV" | "PixelsPerStud" => "number",
        "Color" | "BackgroundColor3" | "BorderColor3" | "TextColor3" | "FogColor" | "Ambient"
        | "OutdoorAmbient" | "TeamColor" | "WaterColor" => "Color3",
        "BrickColor" => "BrickColor",
        "CFrame" => "CFrame",
        "AnchorPoint" => "Vector2",
        "Velocity" | "Orientation" | "AssemblyLinearVelocity" | "AssemblyAngularVelocity"
        | "AssemblyCenterOfMass" | "CenterOfMass" | "StudsOffset" | "StudsOffsetWorldSpace" => {
            "Vector3"
        }
        "Parent" | "PrimaryPart" | "Adornee" | "CameraSubject" | "SelectionImageObject" => {
            "Instance"
        }
        "FontFace" => "Font",
        "Material" => "Enum.Material",
        "Shape" => "Enum.PartType",
        "Face" => "Enum.NormalId",
        "TopSurface" | "BottomSurface" | "LeftSurface" | "RightSurface" | "FrontSurface"
        | "BackSurface" => "Enum.SurfaceType",
        "TextXAlignment" => "Enum.TextXAlignment",
        "TextYAlignment" => "Enum.TextYAlignment",
        "ZIndexBehavior" => "Enum.ZIndexBehavior",
        "ScaleType" => "Enum.ScaleType",
        "CameraType" => "Enum.CameraType",
        "RunContext" => "Enum.RunContext",
        "LevelOfDetail" => "Enum.LevelOfDetail",
        "Font" => "Enum.Font",
        "Size" | "Position" => {
            if is_gui_class(owner_class) {
                "UDim2"
            } else {
                "Vector3"
            }
        }
        "CanvasSize" => {
            if owner_class == "SurfaceGui" {
                "Vector2"
            } else {
                "UDim2"
            }
        }
        _ => {
            if name.ends_with("Color3") {
                "Color3"
            } else if name.ends_with("Transparency") || name.ends_with("Speed") {
                "number"
            } else if name.starts_with("Can") {
                "bool"
            } else {
                return None;
            }
        }
    };
    Some(ty.to_string())
}
