//! Roblox XML place/model (`.rbxlx` / `.rbxmx`) reader and writer.

use std::collections::{BTreeMap, HashMap};

use rbx_core::{cframe_from_value, Color3, InstanceId, Scene, Value};
use roxmltree::{Document, Node};

use crate::error::FormatError;

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn fmt_f64(v: f64) -> String {
    if v == 0.0 {
        // Avoid "-0" surprises.
        "0".to_string()
    } else if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v}");
        s
    }
}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

fn direct_text(node: Node) -> String {
    let mut s = String::new();
    for child in node.children() {
        if child.is_text() {
            if let Some(t) = child.text() {
                s.push_str(t);
            }
        }
    }
    s
}

fn child_elem<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

fn child_text(node: Node, name: &str) -> Option<String> {
    child_elem(node, name).map(direct_text)
}

fn parse_f32_node(node: Node, name: &str, default: f32) -> f32 {
    child_text(node, name)
        .and_then(|t| t.trim().parse::<f32>().ok())
        .unwrap_or(default)
}

fn parse_f64_text(s: &str) -> Option<f64> {
    let t = s.trim();
    match t {
        "inf" | "Inf" | "+inf" | "INF" => Some(f64::INFINITY),
        "-inf" | "-Inf" => Some(f64::NEG_INFINITY),
        "nan" | "NaN" | "NAN" => Some(f64::NAN),
        _ => t.parse::<f64>().ok(),
    }
}

fn parse_primitive_value(node: Node) -> Value {
    let tag = node.tag_name().name();
    let raw = direct_text(node);
    let t = raw.trim();
    match tag {
        "bool" => Value::Bool(t.eq_ignore_ascii_case("true") || t == "1"),
        "int" | "int64" | "token" | "EnumItem" => match t.parse::<i64>() {
            Ok(n) => Value::Number(n as f64),
            Err(_) => Value::String(t.to_string()),
        },
        "float" | "double" => match parse_f64_text(t) {
            Some(n) => Value::Number(n),
            None => Value::String(raw),
        },
        "string" => Value::String(raw),
        "ProtectedString" => Value::String(raw),
        "BinaryString" => Value::String(raw),
        "SharedString" => Value::String(raw),
        "Content" => {
            if let Some(url) = child_elem(node, "url") {
                let u = direct_text(url);
                if u == "null" {
                    Value::Nil
                } else {
                    Value::String(u)
                }
            } else if let Some(null) = child_elem(node, "null") {
                let _ = null;
                Value::Nil
            } else if t.is_empty() || t == "null" {
                Value::Nil
            } else {
                Value::String(raw)
            }
        }
        "Ref" => {
            if t == "null" || t.is_empty() {
                Value::Nil
            } else {
                // Referents are resolved in a second pass; keep raw marker.
                Value::String(format!("\u{1}REF:{t}"))
            }
        }
        "Vector3" => Value::Vector3([
            parse_f32_node(node, "X", 0.0),
            parse_f32_node(node, "Y", 0.0),
            parse_f32_node(node, "Z", 0.0),
        ]),
        "Vector2" => Value::Vector2([
            parse_f32_node(node, "X", 0.0),
            parse_f32_node(node, "Y", 0.0),
        ]),
        "Color3" => Value::Color3([
            parse_f32_node(node, "R", 0.0),
            parse_f32_node(node, "G", 0.0),
            parse_f32_node(node, "B", 0.0),
        ]),
        "Color3uint8" => {
            if child_elem(node, "R").is_some() {
                Value::Color3([
                    parse_f32_node(node, "R", 0.0),
                    parse_f32_node(node, "G", 0.0),
                    parse_f32_node(node, "B", 0.0),
                ])
            } else {
                let v = t.parse::<u64>().unwrap_or(0xFFFFFFFF) as u32;
                let c = Color3::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8);
                Value::Color3(c.to_array())
            }
        }
        "CoordinateFrame" | "OptionalCoordinateFrame" => {
            if let Some(n) = child_elem(node, "null") {
                let _ = n;
                if t.is_empty() {
                    return Value::Nil;
                }
            }
            let mut m = BTreeMap::new();
            for key in [
                "X", "Y", "Z", "R00", "R01", "R02", "R10", "R11", "R12", "R20", "R21", "R22",
            ] {
                let default = if key.starts_with('R') { 0.0 } else { 0.0 };
                m.insert(
                    key.to_string(),
                    Value::Number(parse_f64_node(node, key, default)),
                );
            }
            // If matrix elements were omitted, fill identity.
            let has_r = child_elem(node, "R00").is_some();
            if !has_r {
                let ident = [
                    ("R00", 1.0),
                    ("R01", 0.0),
                    ("R02", 0.0),
                    ("R10", 0.0),
                    ("R11", 1.0),
                    ("R12", 0.0),
                    ("R20", 0.0),
                    ("R21", 0.0),
                    ("R22", 1.0),
                ];
                for (k, v) in ident {
                    m.insert(k.to_string(), Value::Number(v));
                }
            }
            Value::Map(m)
        }
        "UDim" => {
            let mut m = BTreeMap::new();
            m.insert(
                "Scale".to_string(),
                Value::Number(parse_f64_node(node, "S", 0.0)),
            );
            m.insert(
                "Offset".to_string(),
                Value::Number(parse_f64_node(node, "O", 0.0)),
            );
            Value::Map(m)
        }
        "UDim2" => {
            let mut m = BTreeMap::new();
            m.insert(
                "XScale".to_string(),
                Value::Number(parse_f64_node(node, "XS", 0.0)),
            );
            m.insert(
                "XOffset".to_string(),
                Value::Number(parse_f64_node(node, "XO", 0.0)),
            );
            m.insert(
                "YScale".to_string(),
                Value::Number(parse_f64_node(node, "YS", 0.0)),
            );
            m.insert(
                "YOffset".to_string(),
                Value::Number(parse_f64_node(node, "YO", 0.0)),
            );
            Value::Map(m)
        }
        "BrickColor" => match t.parse::<i64>() {
            Ok(n) => Value::Number(n as f64),
            Err(_) => Value::String(raw),
        },
        "NumberRange" => {
            // Format is "min max" or "min, max" or child elements.
            let nums: Vec<f64> = t
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse::<f64>().ok())
                .collect();
            let min = child_text(node, "Min")
                .and_then(|s| s.trim().parse::<f64>().ok())
                .or_else(|| nums.first().copied())
                .unwrap_or(0.0);
            let max = child_text(node, "Max")
                .and_then(|s| s.trim().parse::<f64>().ok())
                .or_else(|| nums.get(1).copied())
                .unwrap_or(min);
            let mut m = BTreeMap::new();
            m.insert("Min".to_string(), Value::Number(min));
            m.insert("Max".to_string(), Value::Number(max));
            Value::Map(m)
        }
        "NumberSequence" | "ColorSequence" => {
            let mut arr = Vec::new();
            for kp in node.children().filter(|c| c.is_element()) {
                if kp.tag_name().name() != "Keypoint" && kp.tag_name().name() != "keypoint" {
                    continue;
                }
                let mut m = BTreeMap::new();
                if let Some(tv) = child_text(kp, "Time") {
                    if let Ok(v) = tv.trim().parse::<f64>() {
                        m.insert("Time".to_string(), Value::Number(v));
                    }
                }
                if let Some(ev) = child_elem(kp, "Value") {
                    if tag == "NumberSequence" {
                        if let Ok(v) = direct_text(ev).trim().parse::<f64>() {
                            m.insert("Value".to_string(), Value::Number(v));
                        }
                    } else {
                        let mut cm = BTreeMap::new();
                        for comp in ["R", "G", "B"] {
                            cm.insert(
                                comp.to_string(),
                                Value::Number(parse_f64_node(ev, comp, 0.0)),
                            );
                        }
                        m.insert("Value".to_string(), Value::Color3([
                            parse_f32_node(ev, "R", 0.0),
                            parse_f32_node(ev, "G", 0.0),
                            parse_f32_node(ev, "B", 0.0),
                        ]));
                        let _ = cm;
                    }
                }
                if let Some(ev) = child_text(kp, "Envelope") {
                    if let Ok(v) = ev.trim().parse::<f64>() {
                        m.insert("Envelope".to_string(), Value::Number(v));
                    }
                }
                arr.push(Value::Map(m));
            }
            Value::Array(arr)
        }
        "Array" => {
            let mut arr = Vec::new();
            for item in node.children().filter(|c| c.is_element()) {
                let val_node = if item.tag_name().name() == "Item" {
                    item.children().find(|c| c.is_element()).unwrap_or(item)
                } else {
                    item
                };
                arr.push(parse_generic_value(val_node));
            }
            Value::Array(arr)
        }
        "Map" => {
            let mut m = BTreeMap::new();
            for entry in node.children().filter(|c| c.is_element()) {
                let key = entry.attribute("key").unwrap_or("").to_string();
                let val = entry
                    .children()
                    .find(|c| c.is_element())
                    .map(parse_generic_value)
                    .unwrap_or(Value::Nil);
                m.insert(key, val);
            }
            Value::Map(m)
        }
        _ => parse_unknown(node),
    }
}

fn parse_generic_value(node: Node) -> Value {
    let tag = node.tag_name().name();
    match tag {
        "bool" => Value::Bool(direct_text(node).trim().eq_ignore_ascii_case("true")),
        "int" | "int64" | "token" | "EnumItem" => direct_text(node)
            .trim()
            .parse::<i64>()
            .map(|n| Value::Number(n as f64))
            .unwrap_or_else(|_| Value::String(direct_text(node))),
        "float" | "double" => parse_f64_text(&direct_text(node))
            .map(Value::Number)
            .unwrap_or_else(|| Value::String(direct_text(node))),
        "string" | "ProtectedString" | "Content" => Value::String(direct_text(node)),
        "Ref" => {
            let t = direct_text(node);
            let t = t.trim();
            if t == "null" || t.is_empty() {
                Value::Nil
            } else {
                Value::String(format!("\u{1}REF:{t}"))
            }
        }
        _ => parse_primitive_value(node),
    }
}

fn parse_unknown(node: Node) -> Value {
    let children: Vec<Node> = node.children().filter(|c| c.is_element()).collect();
    if !children.is_empty() {
        let mut m = BTreeMap::new();
        for c in children {
            let key = c
                .attribute("name")
                .map(|s| s.to_string())
                .unwrap_or_else(|| c.tag_name().name().to_string());
            m.insert(key, parse_generic_value(c));
        }
        return Value::Map(m);
    }
    let raw = direct_text(node);
    let t = raw.trim();
    if t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("false") {
        return Value::Bool(t.eq_ignore_ascii_case("true"));
    }
    if let Ok(n) = t.parse::<f64>() {
        return Value::Number(n);
    }
    Value::String(raw)
}

fn parse_f64_node(node: Node, name: &str, default: f64) -> f64 {
    child_text(node, name)
        .and_then(|t| parse_f64_text(&t))
        .unwrap_or(default)
}

fn canonical_property_name(xml_name: &str) -> String {
    match xml_name {
        "size" => "Size".to_string(),
        "Color3uint8" => "Color".to_string(),
        other => other.to_string(),
    }
}

struct RawItem {
    referent: String,
    class_name: String,
    props: BTreeMap<String, Value>,
    parent_ref: Option<String>,
    parent_nesting: Option<String>,
    children_refs: Vec<String>,
}

struct ParseCtx {
    items: Vec<RawItem>,
    by_ref: HashMap<String, usize>,
    auto_ref: usize,
}

impl ParseCtx {
    fn new() -> Self {
        Self {
            items: Vec::new(),
            by_ref: HashMap::new(),
            auto_ref: 0,
        }
    }

    fn next_auto_ref(&mut self) -> String {
        loop {
            self.auto_ref += 1;
            let r = format!("RBXAUTO{}", self.auto_ref);
            if !self.by_ref.contains_key(&r) {
                return r;
            }
        }
    }

    fn collect_item(&mut self, node: Node, parent_nesting: Option<String>) -> Result<String, FormatError> {
        let class_name = node
            .attribute("class")
            .ok_or_else(|| FormatError::Xml("Item missing class attribute".into()))?
            .to_string();
        let referent = match node.attribute("referent") {
            Some(r) if !r.is_empty() => r.to_string(),
            _ => self.next_auto_ref(),
        };

        let mut props = BTreeMap::new();
        let mut parent_ref = None;

        if let Some(props_node) = child_elem(node, "Properties") {
            for prop in props_node.children().filter(|c| c.is_element()) {
                let Some(name) = prop.attribute("name") else {
                    // Some property nodes lack a name (e.g. attributes); ignore.
                    continue;
                };
                let val = parse_primitive_value(prop);
                if name == "Parent" {
                    if let Value::String(s) = &val {
                        if let Some(r) = s.strip_prefix("\u{1}REF:") {
                            parent_ref = Some(r.to_string());
                        }
                    }
                    continue;
                }
                let key = canonical_property_name(name);
                props.insert(key, val);
            }
        }

        let mut children_refs = Vec::new();
        // Assign the referent first so nested items can refer to us.  Duplicate
        // referents are given a fresh unique key.
        let idx = self.items.len();
        let mut final_referent = referent.clone();
        if self.by_ref.contains_key(&final_referent) {
            final_referent = self.next_auto_ref();
        }
        let mut item = RawItem {
            referent: final_referent.clone(),
            class_name,
            props,
            parent_ref,
            parent_nesting: parent_nesting.clone(),
            children_refs: Vec::new(),
        };
        item.children_refs = children_refs.clone();
        self.items.push(item);
        self.by_ref.insert(final_referent.clone(), idx);

        for child in node.children().filter(|c| c.is_element() && c.tag_name().name() == "Item") {
            let child_ref = self.collect_item(child, Some(final_referent.clone()))?;
            children_refs.push(child_ref);
        }
        let item_ref = final_referent;
        self.items[idx].children_refs = children_refs;
        Ok(item_ref)
    }
}

fn resolve_refs_in_value(v: &Value, ref_map: &HashMap<String, InstanceId>) -> Value {
    match v {
        Value::String(s) => {
            if let Some(r) = s.strip_prefix("\u{1}REF:") {
                if r == "null" || r.is_empty() {
                    Value::Nil
                } else {
                    match ref_map.get(r) {
                        Some(id) => Value::Instance(*id),
                        None => Value::Nil,
                    }
                }
            } else {
                v.clone()
            }
        }
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|x| resolve_refs_in_value(x, ref_map))
                .collect(),
        ),
        Value::Map(m) => {
            let mut out = BTreeMap::new();
            for (k, val) in m {
                out.insert(k.clone(), resolve_refs_in_value(val, ref_map));
            }
            Value::Map(out)
        }
        _ => v.clone(),
    }
}

/// Parse a Roblox XML place/model document into a [`Scene`].
pub fn parse_xml(input: &str) -> Result<Scene, FormatError> {
    let trimmed = input.trim_start_matches('\u{feff}');
    let doc = Document::parse(trimmed).map_err(|e| FormatError::Xml(e.to_string()))?;
    let root = doc.root_element();
    if root.tag_name().name() != "roblox" {
        return Err(FormatError::Xml(format!(
            "expected <roblox> root element, found <{}>",
            root.tag_name().name()
        )));
    }

    let mut ctx = ParseCtx::new();
    for item in root.children().filter(|c| c.is_element() && c.tag_name().name() == "Item") {
        ctx.collect_item(item, None)?;
    }

    let mut scene = Scene::new();
    let root_id = scene.root;
    let mut ref_map: HashMap<String, InstanceId> = HashMap::new();
    ref_map.insert("null".to_string(), root_id);

    // Pass 1: assign ids and insert placeholder instances.
    let mut data_model_ref: Option<String> = None;
    for item in &ctx.items {
        if item.class_name == "DataModel" {
            data_model_ref = Some(item.referent.clone());
            ref_map.insert(item.referent.clone(), root_id);
            continue;
        }
        let id = scene.next_id;
        scene.next_id += 1;
        ref_map.insert(item.referent.clone(), id);
        let name = item
            .props
            .get("Name")
            .and_then(|v| v.as_str())
            .unwrap_or(&item.class_name)
            .to_string();
        let enabled = match item.props.get("Enabled") {
            Some(Value::Bool(b)) => *b,
            _ => true,
        };
        // Use defaults for properties the file omits?  Preserve file fidelity:
        // only import what is present.  Editor presets are applied on create.
        let mut props = BTreeMap::new();
        props.insert("Name".to_string(), Value::String(name.clone()));
        scene.instances.insert(
            id,
            rbx_core::Instance {
                id,
                class_name: item.class_name.clone(),
                name,
                parent: None,
                children: Vec::new(),
                properties: props,
                enabled,
            },
        );
    }

    // Merge DataModel properties into root if present, and map its children.
    if let Some(dm_ref) = &data_model_ref {
        if let Some(dm) = ctx.by_ref.get(dm_ref).and_then(|i| ctx.items.get(*i)) {
            for (k, v) in &dm.props {
                let resolved = resolve_refs_in_value(v, &ref_map);
                if k == "Name" {
                    if let Value::String(s) = &resolved {
                        scene.instances.get_mut(&root_id).unwrap().name = s.clone();
                        scene
                            .instances
                            .get_mut(&root_id)
                            .unwrap()
                            .properties
                            .insert("Name".to_string(), Value::String(s.clone()));
                    }
                } else {
                    scene
                        .instances
                        .get_mut(&root_id)
                        .unwrap()
                        .properties
                        .insert(k.clone(), resolved);
                }
            }
        }
    }

    // Pass 2: properties and hierarchy.
    for item in &ctx.items {
        if item.class_name == "DataModel" {
            continue;
        }
        let Some(id) = ref_map.get(&item.referent).copied() else {
            continue;
        };
        if let Some(inst) = scene.instances.get_mut(&id) {
            for (k, v) in &item.props {
                let resolved = resolve_refs_in_value(v, &ref_map);
                if k == "Name" {
                    if let Value::String(s) = &resolved {
                        inst.name = s.clone();
                        inst.properties.insert("Name".to_string(), resolved);
                    } else {
                        inst.properties.insert(k.clone(), resolved);
                    }
                } else {
                    inst.properties.insert(k.clone(), resolved);
                }
            }
        }
    }

    // Determine parents: nesting takes precedence; otherwise Parent ref property;
    // otherwise DataModel/root.
    let dm_children: Vec<String> = data_model_ref
        .as_ref()
        .and_then(|r| ctx.by_ref.get(r))
        .map(|i| ctx.items[*i].children_refs.clone())
        .unwrap_or_default();
    let dm_child_set: std::collections::HashSet<String> = dm_children.into_iter().collect();

    let mut parent_of: HashMap<InstanceId, Option<InstanceId>> = HashMap::new();
    for item in &ctx.items {
        if item.class_name == "DataModel" {
            continue;
        }
        let Some(id) = ref_map.get(&item.referent).copied() else {
            continue;
        };
        let mut parent_id: Option<InstanceId> = None;
        if let Some(nest_ref) = &item.parent_nesting {
            if Some(nest_ref) == data_model_ref.as_ref() {
                parent_id = Some(root_id);
            } else if let Some(pid) = ref_map.get(nest_ref) {
                parent_id = Some(*pid);
            } else if data_model_ref.as_deref() == Some(nest_ref.as_str()) {
                parent_id = Some(root_id);
            }
        }
        if parent_id.is_none() && item.parent_nesting.is_none() && dm_child_set.contains(&item.referent) {
            parent_id = Some(root_id);
        }
        if let Some(pr) = &item.parent_ref {
            if parent_id.is_none() || parent_id == Some(root_id) {
                if let Some(pid) = ref_map.get(pr) {
                    parent_id = Some(*pid);
                } else if pr == "null" {
                    parent_id = Some(root_id);
                }
            }
        }
        if parent_id.is_none() {
            parent_id = Some(root_id);
        }
        parent_of.insert(id, parent_id);
    }

    for (child_id, parent_id) in &parent_of {
        if let Some(pid) = parent_id {
            if *pid == *child_id {
                continue;
            }
            if let Some(pinst) = scene.instances.get_mut(pid) {
                if !pinst.children.contains(child_id) {
                    pinst.children.push(*child_id);
                }
            }
            if let Some(cinst) = scene.instances.get_mut(child_id) {
                cinst.parent = Some(*pid);
            }
        }
    }

    scene.version = scene.version.wrapping_add(1);
    Ok(scene)
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

struct Writer {
    out: String,
}

impl Writer {
    fn new() -> Self {
        Self {
            out: String::with_capacity(4096),
        }
    }

    fn indent(&mut self, depth: usize) {
        for _ in 0..depth {
            self.out.push_str("  ");
        }
    }

    fn write_children_items(&mut self, scene: &Scene, parent: InstanceId, depth: usize) {
        let Some(inst) = scene.get(parent) else {
            return;
        };
        for cid in &inst.children {
            self.write_item(scene, *cid, depth);
        }
    }

    fn write_item(&mut self, scene: &Scene, id: InstanceId, depth: usize) {
        let Some(inst) = scene.get(id) else {
            return;
        };
        self.indent(depth);
        self.out.push_str(&format!(
            "<Item class=\"{}\" referent=\"RBX{}\">\n",
            escape(&inst.class_name),
            id
        ));
        self.indent(depth + 1);
        self.out.push_str("<Properties>\n");

        let mut props = inst.properties.clone();
        props.insert("Name".to_string(), Value::String(inst.name.clone()));
        props.remove("Parent");
        for (key, value) in &props {
            self.write_property(key, value, depth + 2);
        }

        self.indent(depth + 1);
        self.out.push_str("</Properties>\n");
        for cid in &inst.children {
            self.write_item(scene, *cid, depth + 1);
        }
        self.indent(depth);
        self.out.push_str("</Item>\n");
    }

    fn write_property(&mut self, key: &str, value: &Value, depth: usize) {
        if key == "Size" || key == "size" {
            // Roblox serializes BasePart size as lowercase `size`; use that for
            // Vector3 sizes, keep generic handling otherwise.
            if let Value::Vector3(v) = value {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<Vector3 name=\"size\"><X>{}</X><Y>{}</Y><Z>{}</Z></Vector3>\n",
                    fmt_f32(v[0]),
                    fmt_f32(v[1]),
                    fmt_f32(v[2])
                ));
                return;
            }
        }
        if key == "Source" {
            if let Value::String(s) = value {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<ProtectedString name=\"Source\">{}</ProtectedString>\n",
                    escape(s)
                ));
                return;
            }
        }
        self.write_typed(key, value, depth);
    }

    fn write_typed(&mut self, key: &str, value: &Value, depth: usize) {
        let name = escape(key);
        match value {
            Value::Nil => {
                self.indent(depth);
                self.out.push_str(&format!("<Ref name=\"{name}\">null</Ref>\n"));
            }
            Value::Bool(b) => {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<bool name=\"{name}\">{}</bool>\n",
                    if *b { "true" } else { "false" }
                ));
            }
            Value::Number(n) => {
                self.indent(depth);
                if n.is_finite() && n.fract() == 0.0 && n.abs() <= i32::MAX as f64 {
                    self.out.push_str(&format!(
                        "<int name=\"{name}\">{}</int>\n",
                        *n as i64
                    ));
                } else {
                    self.out.push_str(&format!(
                        "<float name=\"{name}\">{}</float>\n",
                        fmt_f64(*n)
                    ));
                }
            }
            Value::String(s) => {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<string name=\"{name}\">{}</string>\n",
                    escape(s)
                ));
            }
            Value::Vector2(v) => {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<Vector2 name=\"{name}\"><X>{}</X><Y>{}</Y></Vector2>\n",
                    fmt_f32(v[0]),
                    fmt_f32(v[1])
                ));
            }
            Value::Vector3(v) => {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<Vector3 name=\"{name}\"><X>{}</X><Y>{}</Y><Z>{}</Z></Vector3>\n",
                    fmt_f32(v[0]),
                    fmt_f32(v[1]),
                    fmt_f32(v[2])
                ));
            }
            Value::Color3(c) => {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<Color3 name=\"{name}\"><R>{}</R><G>{}</G><B>{}</B></Color3>\n",
                    fmt_f32(c[0]),
                    fmt_f32(c[1]),
                    fmt_f32(c[2])
                ));
            }
            Value::Instance(id) => {
                self.indent(depth);
                self.out.push_str(&format!(
                    "<Ref name=\"{name}\">RBX{}</Ref>\n",
                    id
                ));
            }
            Value::Array(arr) => {
                self.indent(depth);
                self.out.push_str(&format!("<Array name=\"{name}\">\n"));
                for item in arr {
                    self.indent(depth + 1);
                    self.out.push_str("<Item>");
                    self.write_inline_value(item);
                    self.out.push_str("</Item>\n");
                }
                self.indent(depth);
                self.out.push_str("</Array>\n");
            }
            Value::Map(m) => {
                if let Some(cf) = cframe_from_value(value) {
                    self.indent(depth);
                    self.out.push_str(&format!("<CoordinateFrame name=\"{name}\">"));
                    self.out.push_str(&format!(
                        "<X>{}</X><Y>{}</Y><Z>{}</Z>",
                        fmt_f32(cf.position.x),
                        fmt_f32(cf.position.y),
                        fmt_f32(cf.position.z)
                    ));
                    let keys = [
                        "R00", "R01", "R02", "R10", "R11", "R12", "R20", "R21", "R22",
                    ];
                    for (i, k) in keys.iter().enumerate() {
                        self.out
                            .push_str(&format!("<{k}>{}</{k}>", fmt_f32(cf.rotation[i])));
                    }
                    self.out.push_str("</CoordinateFrame>\n");
                    return;
                }
                if m.contains_key("XScale") && m.contains_key("YScale") {
                    if let Some(u) = rbx_core::udim2_from_value(value) {
                        self.indent(depth);
                        self.out.push_str(&format!(
                            "<UDim2 name=\"{name}\"><XS>{}</XS><XO>{}</XO><YS>{}</YS><YO>{}</YO></UDim2>\n",
                            fmt_f32(u.x.scale),
                            u.x.offset,
                            fmt_f32(u.y.scale),
                            u.y.offset
                        ));
                        return;
                    }
                }
                if m.contains_key("Scale") && m.contains_key("Offset") && m.len() == 2 {
                    self.indent(depth);
                    self.out.push_str(&format!(
                        "<UDim name=\"{name}\"><S>{}</S><O>{}</O></UDim>\n",
                        fmt_f32(m.get("Scale").and_then(|v| v.as_f32()).unwrap_or(0.0)),
                        m.get("Offset").and_then(|v| v.as_i64()).unwrap_or(0)
                    ));
                    return;
                }
                if m.contains_key("Min") && m.contains_key("Max") && m.len() == 2 {
                    self.indent(depth);
                    self.out.push_str(&format!(
                        "<NumberRange name=\"{name}\">{} {}</NumberRange>\n",
                        fmt_f64(m.get("Min").and_then(|v| v.as_f64()).unwrap_or(0.0)),
                        fmt_f64(m.get("Max").and_then(|v| v.as_f64()).unwrap_or(0.0))
                    ));
                    return;
                }
                self.indent(depth);
                self.out.push_str(&format!("<Map name=\"{name}\">\n"));
                for (k, v) in m {
                    self.indent(depth + 1);
                    self.out.push_str(&format!("<Entry key=\"{}\">", escape(k)));
                    self.write_inline_value(v);
                    self.out.push_str("</Entry>\n");
                }
                self.indent(depth);
                self.out.push_str("</Map>\n");
            }
        }
    }

    fn write_inline_value(&mut self, value: &Value) {
        match value {
            Value::Nil => self.out.push_str("<Ref>null</Ref>"),
            Value::Bool(b) => self
                .out
                .push_str(&format!("<bool>{}</bool>", if *b { "true" } else { "false" })),
            Value::Number(n) => {
                if n.is_finite() && n.fract() == 0.0 && n.abs() <= i32::MAX as f64 {
                    self.out.push_str(&format!("<int>{}</int>", *n as i64));
                } else {
                    self.out.push_str(&format!("<float>{}</float>", fmt_f64(*n)));
                }
            }
            Value::String(s) => self.out.push_str(&format!("<string>{}</string>", escape(s))),
            Value::Vector2(v) => self.out.push_str(&format!(
                "<Vector2><X>{}</X><Y>{}</Y></Vector2>",
                fmt_f32(v[0]),
                fmt_f32(v[1])
            )),
            Value::Vector3(v) => self.out.push_str(&format!(
                "<Vector3><X>{}</X><Y>{}</Y><Z>{}</Z></Vector3>",
                fmt_f32(v[0]),
                fmt_f32(v[1]),
                fmt_f32(v[2])
            )),
            Value::Color3(c) => self.out.push_str(&format!(
                "<Color3><R>{}</R><G>{}</G><B>{}</B></Color3>",
                fmt_f32(c[0]),
                fmt_f32(c[1]),
                fmt_f32(c[2])
            )),
            Value::Instance(id) => self.out.push_str(&format!("<Ref>RBX{}</Ref>", id)),
            Value::Array(arr) => {
                self.out.push_str("<Array>");
                for a in arr {
                    self.out.push_str("<Item>");
                    self.write_inline_value(a);
                    self.out.push_str("</Item>");
                }
                self.out.push_str("</Array>");
            }
            Value::Map(m) => {
                self.out.push_str("<Map>");
                for (k, v) in m {
                    self.out.push_str(&format!("<Entry key=\"{}\">", escape(k)));
                    self.write_inline_value(v);
                    self.out.push_str("</Entry>");
                }
                self.out.push_str("</Map>");
            }
        }
    }
}

fn fmt_f32(v: f32) -> String {
    fmt_f64(v as f64)
}

/// Serialize a [`Scene`] to Roblox XML (`.rbxlx` / `.rbxmx` text).
pub fn write_xml(scene: &Scene) -> String {
    let mut w = Writer::new();
    w.out.push_str("<roblox version=\"4\">\n");
    w.out.push_str("  <External>null</External>\n");
    w.out.push_str("  <External>nil</External>\n");
    w.write_children_items(scene, scene.root, 1);
    w.out.push_str("</roblox>\n");
    w.out
}
