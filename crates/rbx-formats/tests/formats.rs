use std::collections::BTreeMap;
use std::path::Path;

use rbx_core::{
    cframe_to_value, udim2_to_value, CFrame, InstanceId, Scene, UDim2, Value, Vector3,
};
use rbx_formats::{
    detect_format, load_place, parse_binary, parse_binary_file, parse_xml, save_place,
    write_xml, FileFormat, FormatError,
};

fn fixture(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

fn prop_f32(scene: &Scene, id: InstanceId, key: &str) -> Option<f32> {
    scene.get_property(id, key).and_then(|v| v.as_f32())
}

// ---------------------------------------------------------------------------
// XML parsing tests
// ---------------------------------------------------------------------------

#[test]
fn parse_realistic_rbxlx_fixture() {
    let xml = fixture("realistic.rbxlx");
    assert_eq!(detect_format(xml.as_bytes()), FileFormat::Xml);

    let scene = parse_xml(&xml).expect("fixture parses");

    // Services are top-level children of the root.
    let ws = scene.get_service("Workspace").expect("Workspace");
    let lighting = scene.get_service("Lighting").expect("Lighting");
    let rs = scene.get_service("ReplicatedStorage").expect("ReplicatedStorage");
    let sg = scene.get_service("StarterGui").expect("StarterGui");
    assert_eq!(scene.get(ws).unwrap().class_name, "Workspace");
    assert_eq!(scene.full_name(ws), "Workspace");

    // Workspace properties
    assert_eq!(prop_f32(&scene, ws, "Gravity"), Some(196.2));
    assert_eq!(
        scene.get_property(ws, "StreamingEnabled"),
        Some(&Value::Bool(false))
    );

    // Baseplate part properties
    let base = scene.find_child(ws, "Baseplate").expect("Baseplate");
    assert_eq!(scene.get(base).unwrap().class_name, "Part");
    assert_eq!(
        scene.get_property(base, "Size"),
        Some(&Value::Vector3([512.0, 20.0, 512.0]))
    );
    assert_eq!(
        scene.get_property(base, "Anchored"),
        Some(&Value::Bool(true))
    );
    let cf = scene.get_cframe(base).expect("CFrame");
    assert_eq!(cf.position.y, -10.0);
    assert_eq!(cf.rotation[0], 1.0);
    assert_eq!(cf.rotation[4], 1.0);
    // Material token is preserved numerically
    assert_eq!(scene.get_property(base, "Material"), Some(&Value::Number(256.0)));
    assert_eq!(
        scene.get_property(base, "BrickColor"),
        Some(&Value::Number(194.0))
    );
    // Color3uint8 maps onto canonical "Color" as floating Color3.
    let color = scene
        .get_property(base, "Color")
        .and_then(|v| v.as_color3())
        .expect("Color");
    assert!((color[0] - 0.639).abs() < 0.01, "color={color:?}");
    assert!((color[1] - 0.635).abs() < 0.01, "color={color:?}");
    assert!((color[2] - 0.647).abs() < 0.01, "color={color:?}");

    // SpawnLocation is nested directly under Workspace
    let spawn = scene.find_child(ws, "SpawnLocation").expect("SpawnLocation");
    assert_eq!(
        scene.get_property(spawn, "Size"),
        Some(&Value::Vector3([12.0, 1.0, 12.0]))
    );
    assert_eq!(scene.get_property(spawn, "Neutral"), Some(&Value::Bool(true)));

    // Nested Model -> Part, Script
    let model = scene.find_child(ws, "Props").expect("Props model");
    assert_eq!(scene.get(model).unwrap().class_name, "Model");
    let crate_part = scene.find_child(model, "Crate").expect("Crate");
    assert_eq!(scene.full_name(crate_part), "Workspace/Props/Crate");
    assert_eq!(scene.get_path(crate_part), "/Workspace/Props/Crate");
    let color2 = scene
        .get_property(crate_part, "Color")
        .and_then(|v| v.as_color3())
        .unwrap();
    assert!((color2[0] - 0.7686).abs() < 0.01);

    let script = scene.find_child(model, "Hello").expect("Hello script");
    assert_eq!(scene.get(script).unwrap().class_name, "Script");
    assert_eq!(
        scene.get_property(script, "Source"),
        Some(&Value::String("print(\"hello from crate\")".to_string()))
    );

    // Lighting
    assert_eq!(prop_f32(&scene, lighting, "ClockTime"), Some(14.5));

    // ReplicatedStorage -> ModuleScript, Folder -> StringValue, Part
    let util = scene.find_child(rs, "Util").expect("Util");
    assert_eq!(
        scene.get_property(util, "Source"),
        Some(&Value::String("return { version = 1 }".to_string()))
    );
    let assets = scene.find_child(rs, "Assets").expect("Assets");
    let greeting = scene.find_child(assets, "Greeting").expect("Greeting");
    assert_eq!(
        scene.get_property(greeting, "Value"),
        Some(&Value::String("hello & welcome".to_string()))
    );
    let floating = scene.find_child(assets, "Floating").expect("Floating");
    assert_eq!(
        scene.get_property(floating, "Size"),
        Some(&Value::Vector3([2.0, 2.0, 2.0]))
    );

    // GUI hierarchy and UDim2 / Color3 / Content / NumberRange
    let hud = scene.find_child(sg, "HUD").expect("HUD");
    assert_eq!(scene.get(hud).unwrap().class_name, "ScreenGui");
    let title = scene.find_child(hud, "Title").expect("Title");
    assert_eq!(
        scene.get_property(title, "Text"),
        Some(&Value::String("Hello World".to_string()))
    );
    let pos = rbx_core::udim2_from_value(scene.get_property(title, "Position").unwrap()).unwrap();
    assert_eq!(pos, UDim2::new(0.5, -100, 0.0, 20));
    let size = rbx_core::udim2_from_value(scene.get_property(title, "Size").unwrap()).unwrap();
    assert_eq!(size, UDim2::new(0.0, 200, 0.0, 50));
    assert_eq!(
        scene.get_property(title, "TextColor3"),
        Some(&Value::Color3([1.0, 0.5, 0.0]))
    );
    assert_eq!(
        scene.get_property(title, "Texture"),
        Some(&Value::String("rbxassetid://123456".to_string()))
    );
    let range = scene.get_property(title, "Range").unwrap().as_map().unwrap();
    assert_eq!(range.get("Min"), Some(&Value::Number(1.0)));
    assert_eq!(range.get("Max"), Some(&Value::Number(10.0)));

    // Flat item with <Ref name="Parent">RBX2</Ref> is attached to Baseplate
    let via = scene.find_child(base, "ViaParentRef").expect("ViaParentRef");
    assert_eq!(scene.full_name(via), "Workspace/Baseplate/ViaParentRef");
    assert!(scene.get_property(via, "Parent").is_none());

    // Unknown / future properties are tolerated best-effort
    let future = scene.find_child(scene.root, "FutureStuff").expect("FutureStuff");
    assert_eq!(
        scene.get_property(future, "Blob"),
        Some(&Value::String("AQID".to_string()))
    );
    let mystery = scene.get_property(future, "Mystery").unwrap().as_map().unwrap();
    assert_eq!(mystery.get("Foo"), Some(&Value::Number(42.0)));
    assert_eq!(
        mystery.get("Bar"),
        Some(&Value::String("text".to_string()))
    );
    let sizes = scene.get_property(future, "Sizes").unwrap().as_array().unwrap();
    assert_eq!(sizes.len(), 2);
    let kp1 = sizes[1].as_map().unwrap();
    assert_eq!(kp1.get("Value"), Some(&Value::Number(3.0)));
    assert_eq!(kp1.get("Envelope"), Some(&Value::Number(0.5)));

    // All referenced instances are reachable from the root.
    let all = scene.descendants(scene.root);
    for id in &all {
        assert!(scene.get(*id).unwrap().parent.is_some(), "orphan {id}");
    }
    assert!(all.contains(&future));
}

#[test]
fn parse_xml_rejects_malformed_and_wrong_root() {
    assert!(matches!(parse_xml("<roblox><Item"), Err(FormatError::Xml(_))));
    assert!(matches!(parse_xml("<notroblox/>"), Err(FormatError::Xml(_))));

    let scene = parse_xml("<roblox version=\"4\"></roblox>").unwrap();
    assert_eq!(scene.instances.len(), 1);
    assert_eq!(scene.get(scene.root).unwrap().class_name, "DataModel");
}

#[test]
fn parse_xml_with_datamodel_item_and_external_ignore() {
    let xml = r#"<roblox version="4">
      <External>null</External>
      <Meta name="ExplicitAutoJoinT">true</Meta>
      <Item class="DataModel" referent="RBX0">
        <Properties><string name="Name">My Game</string></Properties>
        <Item class="Workspace" referent="RBX1">
          <Properties><string name="Name">Workspace</string></Properties>
          <Item class="Part" referent="RBX2">
            <Properties><string name="Name">P</string></Properties>
          </Item>
        </Item>
      </Item>
    </roblox>"#;
    let scene = parse_xml(xml).unwrap();
    assert_eq!(scene.get(scene.root).unwrap().name, "My Game");
    let ws = scene.get_service("Workspace").expect("Workspace mapped from DataModel child");
    let p = scene.find_child(ws, "P").expect("P");
    assert_eq!(scene.full_name(p), "Workspace/P");
}

// ---------------------------------------------------------------------------
// XML writing & roundtrip
// ---------------------------------------------------------------------------

fn build_roundtrip_scene() -> Scene {
    let mut scene = Scene::with_services();
    let ws = scene.get_service("Workspace").unwrap();
    let model = scene.create("Model", "MyModel", Some(ws));
    let part = scene.create("Part", "MyPart", Some(model));
    scene.set_property(part, "Size", Value::Vector3([8.0, 2.0, 4.0]));
    scene.set_property(part, "Anchored", Value::Bool(true));
    scene.set_property(part, "Color", Value::Color3([0.25, 0.5, 0.75]));
    scene.set_property(part, "Transparency", Value::Number(0.25));
    scene.set_cframe(
        part,
        CFrame::from_euler(Vector3::new(1.5, -2.0, 3.0), 0.1, 0.2, 0.3),
    );
    scene.set_property(model, "PrimaryPart", Value::Instance(part));

    let script = scene.create("Script", "Runner", Some(part));
    scene.set_property(
        script,
        "Source",
        Value::String("local x = 1 < 2 and 3 > 2\nprint(\"a & b\", x)".into()),
    );

    let rs = scene.get_service("ReplicatedStorage").unwrap();
    let folder = scene.create("Folder", "Data", Some(rs));
    scene.set_property(folder, "Numbers", Value::Array(vec![
        Value::Number(1.0),
        Value::Number(2.5),
        Value::Bool(false),
        Value::String("three".into()),
    ]));
    let mut custom = BTreeMap::new();
    custom.insert("alpha".to_string(), Value::Vector2([1.0, 2.0]));
    custom.insert(
        "nested".to_string(),
        Value::Map(BTreeMap::from([("k".to_string(), Value::Nil)])),
    );
    scene.set_property(folder, "Custom", Value::Map(custom));

    let sg = scene.get_service("StarterGui").unwrap();
    let gui = scene.create("ScreenGui", "Menu", Some(sg));
    scene.set_enabled(gui, false);
    let label = scene.create("TextLabel", "Title", Some(gui));
    scene.set_property(
        label,
        "Position",
        udim2_to_value(UDim2::new(0.5, -50, 0.25, 10)),
    );
    scene.set_property(label, "Text", Value::String("Hello <World>".into()));
    scene.set_property(label, "TextSize", Value::Number(28.0));
    scene.set_property(label, "Visible", Value::Bool(true));
    let value = scene.create("NumberValue", "Counter", Some(folder));
    scene.set_property(value, "Value", Value::Number(42.0));
    scene
}

#[test]
fn write_xml_shape() {
    let scene = build_roundtrip_scene();
    let xml = write_xml(&scene);
    assert!(xml.starts_with("<roblox version=\"4\">\n"));
    assert!(xml.contains("<External>null</External>\n"));
    assert!(xml.contains("<External>nil</External>\n"));
    assert!(xml.contains("<Item class=\"Workspace\" referent=\"RBX"));
    assert!(xml.contains("<ProtectedString name=\"Source\">"));
    assert!(xml.contains("&lt; 2 and 3 &gt;"));
    assert!(xml.contains("<Color3 name=\"Color\">"));
    assert!(xml.contains("<CoordinateFrame name=\"CFrame\">"));
    assert!(xml.contains("<UDim2 name=\"Position\">"));
    assert!(xml.contains("<Ref name=\"PrimaryPart\">RBX"));
    assert!(xml.ends_with("</roblox>\n"));
}

#[test]
fn xml_roundtrip_preserves_structure_and_properties() {
    let original = build_roundtrip_scene();
    let xml = write_xml(&original);
    let parsed = parse_xml(&xml).expect("roundtrip parses");

    // Names + classes + parent paths match for every instance.
    let orig_desc = original.descendants(original.root);
    let parsed_desc = parsed.descendants(parsed.root);
    assert_eq!(orig_desc.len(), parsed_desc.len());
    for id in &orig_desc {
        let inst = original.get(*id).unwrap();
        let path = original.full_name(*id);
        let pid = parsed.find_by_path(&path).unwrap_or_else(|| panic!("missing {path}"));
        let pinst = parsed.get(pid).unwrap();
        assert_eq!(pinst.class_name, inst.class_name, "class of {path}");
        assert_eq!(pinst.name, inst.name, "name of {path}");
    }

    let ws = parsed.get_service("Workspace").unwrap();
    let model = parsed.find_child(ws, "MyModel").unwrap();
    let part = parsed.find_child(model, "MyPart").unwrap();
    assert_eq!(
        parsed.get_property(part, "Size"),
        Some(&Value::Vector3([8.0, 2.0, 4.0]))
    );
    assert_eq!(parsed.get_property(part, "Anchored"), Some(&Value::Bool(true)));
    assert_eq!(
        parsed.get_property(part, "Color"),
        Some(&Value::Color3([0.25, 0.5, 0.75]))
    );
    assert_eq!(
        parsed.get_property(part, "Transparency"),
        Some(&Value::Number(0.25))
    );
    let cf = parsed.get_cframe(part).unwrap();
    let orig_part = original.find_by_path("Workspace/MyModel/MyPart").unwrap();
    let orig_cf = original.get_cframe(orig_part).unwrap();
    assert!((cf.position.x - 1.5).abs() < 1e-4);
    assert!((cf.position.y + 2.0).abs() < 1e-4);
    assert!((cf.position.z - 3.0).abs() < 1e-4);
    for i in 0..9 {
        assert!((cf.rotation[i] - orig_cf.rotation[i]).abs() < 1e-4, "rot[{i}]");
    }

    // Ref property resolves to the same instance (path equality).
    let primary = parsed.get_property(model, "PrimaryPart").unwrap().as_instance().unwrap();
    assert_eq!(parsed.full_name(primary), "Workspace/MyModel/MyPart");

    let script = parsed.find_child(part, "Runner").unwrap();
    assert_eq!(
        parsed.get_property(script, "Source"),
        Some(&Value::String(
            "local x = 1 < 2 and 3 > 2\nprint(\"a & b\", x)".into()
        ))
    );

    let rs = parsed.get_service("ReplicatedStorage").unwrap();
    let folder = parsed.find_child(rs, "Data").unwrap();
    assert_eq!(
        parsed.get_property(folder, "Numbers"),
        Some(&Value::Array(vec![
            Value::Number(1.0),
            Value::Number(2.5),
            Value::Bool(false),
            Value::String("three".into()),
        ]))
    );
    let custom = parsed.get_property(folder, "Custom").unwrap().as_map().unwrap();
    assert_eq!(custom.get("alpha"), Some(&Value::Vector2([1.0, 2.0])));
    assert_eq!(
        custom.get("nested").unwrap().as_map().unwrap().get("k"),
        Some(&Value::Nil)
    );

    let sg = parsed.get_service("StarterGui").unwrap();
    let gui = parsed.find_child(sg, "Menu").unwrap();
    assert!(!parsed.get(gui).unwrap().enabled);
    assert_eq!(parsed.get_property(gui, "Enabled"), Some(&Value::Bool(false)));
    let label = parsed.find_child(gui, "Title").unwrap();
    assert_eq!(
        rbx_core::udim2_from_value(parsed.get_property(label, "Position").unwrap()).unwrap(),
        UDim2::new(0.5, -50, 0.25, 10)
    );
    assert_eq!(
        parsed.get_property(label, "Text"),
        Some(&Value::String("Hello <World>".into()))
    );
    let counter = parsed.find_child(folder, "Counter").unwrap();
    assert_eq!(
        parsed.get_property(counter, "Value"),
        Some(&Value::Number(42.0))
    );
}

#[test]
fn save_and_load_place_roundtrip_xml() {
    let mut scene = Scene::with_services();
    let ws = scene.get_service("Workspace").unwrap();
    let p = scene.create("Part", "SavedPart", Some(ws));
    scene.set_property(p, "Anchored", Value::Bool(true));
    scene.set_property(p, "Size", Value::Vector3([1.0, 2.0, 3.0]));

    let path = std::env::temp_dir().join(format!(
        "ruststudio_rbx_formats_test_{}.rbxlx",
        std::process::id()
    ));
    save_place(&scene, &path).expect("save_place");
    let loaded = load_place(&path).expect("load_place");
    let _ = std::fs::remove_file(&path);
    let ws2 = loaded.get_service("Workspace").unwrap();
    let p2 = loaded.find_child(ws2, "SavedPart").unwrap();
    assert_eq!(loaded.get(p2).unwrap().class_name, "Part");
    assert_eq!(
        loaded.get_property(p2, "Size"),
        Some(&Value::Vector3([1.0, 2.0, 3.0]))
    );
    assert_eq!(loaded.get_property(p2, "Anchored"), Some(&Value::Bool(true)));
}

// ---------------------------------------------------------------------------
// Binary format tests (synthetic bytes)
// ---------------------------------------------------------------------------

fn push_chunk(out: &mut Vec<u8>, name: &[u8; 4], payload: &[u8], compressed: Option<&[u8]>) {
    out.extend_from_slice(name);
    match compressed {
        Some(c) => {
            out.extend_from_slice(&(c.len() as u32).to_le_bytes());
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        }
        None => {
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        }
    }
    out.extend_from_slice(&0u32.to_le_bytes()); // reserved
    out.extend_from_slice(compressed.unwrap_or(payload));
}

fn push_string(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn binary_header(num_classes: u32, num_instances: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(rbx_formats::binary::BINARY_MAGIC);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&num_classes.to_le_bytes());
    out.extend_from_slice(&num_instances.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(out.len(), 32);
    out
}

fn end_chunk(out: &mut Vec<u8>) {
    push_chunk(out, b"END\0", &[], None);
}

fn meta_payload(pairs: &[(&str, &str)]) -> Vec<u8> {
    let mut p = Vec::new();
    for (k, v) in pairs {
        push_string(&mut p, k);
        push_string(&mut p, v);
    }
    p
}

#[test]
fn detect_format_variants() {
    assert_eq!(detect_format(b"<roblox version=\"4\"></roblox>"), FileFormat::Xml);
    assert_eq!(
        detect_format(b"\xef\xbb\xbf  <roblox version=\"4\"/>"),
        FileFormat::Xml
    );
    assert_eq!(detect_format(b"<?xml version=\"1.0\"?><roblox/>"), FileFormat::Xml);
    assert_eq!(detect_format(b"hello world"), FileFormat::Unknown);
    assert_eq!(detect_format(b""), FileFormat::Unknown);

    let mut b = binary_header(0, 0);
    for chunk in [b"META", b"SSTR", b"INST", b"PROP", b"PRNT"] {
        push_chunk(&mut b, chunk, &[], None);
    }
    assert_eq!(detect_format(&b), FileFormat::Binary);
}

#[test]
fn binary_header_and_meta_chunk() {
    let mut data = binary_header(3, 7);
    let meta = meta_payload(&[("ExplicitAutoJoinT", "true"), ("UnitTest", "Yes")]);
    push_chunk(&mut data, b"META", &meta, None);
    end_chunk(&mut data);

    let file = parse_binary_file(&data).expect("parses container");
    assert_eq!(file.num_classes, 3);
    assert_eq!(file.num_instances, 7);
    assert_eq!(file.metadata.get("ExplicitAutoJoinT").map(String::as_str), Some("true"));
    assert_eq!(file.metadata.get("UnitTest").map(String::as_str), Some("Yes"));
    let names: Vec<String> = file.chunks.iter().map(|c| c.name_str()).collect();
    assert_eq!(names, vec!["META", "END\0"]);

    // No INST => empty scene with metadata preserved.
    let scene = parse_binary(&data).expect("parses empty scene");
    assert_eq!(
        scene.get_property(scene.root, "UnitTest"),
        Some(&Value::String("Yes".into()))
    );
}

#[test]
fn binary_lz4_compressed_chunk_decompresses() {
    let mut data = binary_header(1, 0);
    // LZ4 block encoding of the 5 literal bytes "hello": token 0x50 + literals.
    let lz4_payload = [0x50u8, b'h', b'e', b'l', b'l', b'o'];
    push_chunk(&mut data, b"META", b"hello", Some(&lz4_payload));
    end_chunk(&mut data);

    let file = parse_binary_file(&data).expect("lz4 chunk parses");
    assert_eq!(file.chunks[0].data, b"hello");
    assert_eq!(file.chunks[0].compressed_size, 6);
    assert_eq!(file.chunks[0].uncompressed_size, 5);
}

#[test]
fn binary_invalid_lz4_is_error() {
    let mut data = binary_header(1, 0);
    // 0x50 claims 5 literal bytes but payload has only 2.
    push_chunk(&mut data, b"META", b"xxxxx", Some(&[0x50, b'a', b'b']));
    end_chunk(&mut data);
    assert!(matches!(parse_binary_file(&data), Err(FormatError::Binary(_))));
}

#[test]
fn binary_sstr_shared_strings() {
    let mut data = binary_header(1, 0);
    let mut sstr = Vec::new();
    sstr.extend_from_slice(&0u32.to_le_bytes()); // version
    sstr.extend_from_slice(&2u32.to_le_bytes()); // count
    for s in ["first shared", "second shared"] {
        sstr.extend_from_slice(&[0u8; 16]); // md5 placeholder
        push_string(&mut sstr, s);
    }
    push_chunk(&mut data, b"SSTR", &sstr, None);
    end_chunk(&mut data);

    let file = parse_binary_file(&data).unwrap();
    assert_eq!(file.shared_strings.len(), 2);
    assert_eq!(file.shared_strings[0], b"first shared");
    assert_eq!(file.shared_strings[1], b"second shared");
}

#[test]
fn binary_simple_inst_prop_prnt_to_scene() {
    let mut data = binary_header(2, 3);
    let mut meta = Vec::new();
    push_string(&mut meta, "ExplicitAutoJoinT");
    push_string(&mut meta, "true");
    push_chunk(&mut data, b"META", &meta, None);

    // INST class 1: Folder (referent 100, parent -1)
    let mut inst = Vec::new();
    inst.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut inst, "Folder");
    inst.push(0); // object_format
    inst.extend_from_slice(&1u32.to_le_bytes());
    inst.extend_from_slice(&100i32.to_le_bytes());
    push_chunk(&mut data, b"INST", &inst, None);

    // INST class 2: Part (referents 101 -> Folder, 102 -> root)
    let mut inst2 = Vec::new();
    inst2.extend_from_slice(&2u32.to_le_bytes());
    push_string(&mut inst2, "Part");
    inst2.push(0);
    inst2.extend_from_slice(&2u32.to_le_bytes());
    inst2.extend_from_slice(&101i32.to_le_bytes());
    inst2.extend_from_slice(&102i32.to_le_bytes());
    push_chunk(&mut data, b"INST", &inst2, None);

    // PROP Folder.Name = "MyFolder"
    let mut prop = Vec::new();
    prop.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut prop, "Name");
    prop.push(0x01);
    push_string(&mut prop, "MyFolder");
    push_chunk(&mut data, b"PROP", &prop, None);

    // PROP Part.Name = "MyPart", "OtherPart"
    let mut prop_name = Vec::new();
    prop_name.extend_from_slice(&2u32.to_le_bytes());
    push_string(&mut prop_name, "Name");
    prop_name.push(0x01);
    push_string(&mut prop_name, "MyPart");
    push_string(&mut prop_name, "OtherPart");
    push_chunk(&mut data, b"PROP", &prop_name, None);

    // PROP Part.Anchored = true, false
    let mut prop_anchor = Vec::new();
    prop_anchor.extend_from_slice(&2u32.to_le_bytes());
    push_string(&mut prop_anchor, "Anchored");
    prop_anchor.push(0x02);
    prop_anchor.push(1);
    prop_anchor.push(0);
    push_chunk(&mut data, b"PROP", &prop_anchor, None);

    // PROP Part.Size = (4,1,2), (3,3,3)
    let mut prop_size = Vec::new();
    prop_size.extend_from_slice(&2u32.to_le_bytes());
    push_string(&mut prop_size, "Size");
    prop_size.push(0x0E);
    for v in [4.0f32, 1.0, 2.0, 3.0, 3.0, 3.0] {
        prop_size.extend_from_slice(&v.to_le_bytes());
    }
    push_chunk(&mut data, b"PROP", &prop_size, None);

    // PRNT: 100 -> root (-1), 101 -> 100, 102 -> root (-1)
    let mut prnt = Vec::new();
    prnt.extend_from_slice(&0u32.to_le_bytes()); // version
    prnt.extend_from_slice(&3u32.to_le_bytes()); // count
    for (child, parent) in [(100i32, -1i32), (101, 100), (102, -1)] {
        prnt.extend_from_slice(&child.to_le_bytes());
        prnt.extend_from_slice(&parent.to_le_bytes());
    }
    push_chunk(&mut data, b"PRNT", &prnt, None);
    end_chunk(&mut data);

    let scene = parse_binary(&data).expect("binary scene decodes");
    let folder = scene
        .find_child(scene.root, "MyFolder")
        .expect("folder under root");
    assert_eq!(scene.get(folder).unwrap().class_name, "Folder");
    let p1 = scene.find_child(folder, "MyPart").expect("MyPart under folder");
    assert_eq!(scene.get(p1).unwrap().class_name, "Part");
    assert_eq!(
        scene.get_property(p1, "Size"),
        Some(&Value::Vector3([4.0, 1.0, 2.0]))
    );
    assert_eq!(scene.get_property(p1, "Anchored"), Some(&Value::Bool(true)));
    let p2 = scene.find_child(scene.root, "OtherPart").expect("OtherPart under root");
    assert_eq!(
        scene.get_property(p2, "Size"),
        Some(&Value::Vector3([3.0, 3.0, 3.0]))
    );
    assert_eq!(scene.get_property(p2, "Anchored"), Some(&Value::Bool(false)));
}

#[test]
fn binary_inst_object_format_one_with_service_markers() {
    let mut data = binary_header(1, 1);
    let mut inst = Vec::new();
    inst.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut inst, "Folder");
    inst.push(1); // object_format 1: service markers follow referents
    inst.extend_from_slice(&1u32.to_le_bytes());
    inst.extend_from_slice(&55i32.to_le_bytes());
    inst.push(1); // service marker
    push_chunk(&mut data, b"INST", &inst, None);
    end_chunk(&mut data);

    let scene = parse_binary(&data).expect("object_format 1 parses");
    let folder = scene.find_child(scene.root, "Folder").expect("Folder created");
    assert_eq!(scene.get(folder).unwrap().class_name, "Folder");
}

#[test]
fn binary_unsupported_chunk_returns_structured_error() {
    let mut data = binary_header(0, 0);
    push_chunk(&mut data, b"SIGS", &[1, 2, 3, 4], None);
    end_chunk(&mut data);
    match parse_binary(&data) {
        Err(FormatError::UnsupportedChunk { name }) => assert_eq!(name, "SIGS"),
        other => panic!("expected UnsupportedChunk, got {other:?}"),
    }
}

#[test]
fn binary_unsupported_property_type_returns_structured_error() {
    let mut data = binary_header(1, 1);
    let mut inst = Vec::new();
    inst.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut inst, "Part");
    inst.push(0);
    inst.extend_from_slice(&1u32.to_le_bytes());
    inst.extend_from_slice(&7i32.to_le_bytes());
    push_chunk(&mut data, b"INST", &inst, None);

    let mut prop = Vec::new();
    prop.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut prop, "Weird");
    prop.push(0xFE);
    prop.extend_from_slice(&[0u8; 8]);
    push_chunk(&mut data, b"PROP", &prop, None);
    end_chunk(&mut data);

    match parse_binary(&data) {
        Err(FormatError::UnsupportedProperty {
            class_name,
            property,
            type_id,
        }) => {
            assert_eq!(class_name, "Part");
            assert_eq!(property, "Weird");
            assert_eq!(type_id, 0xFE);
        }
        other => panic!("expected UnsupportedProperty, got {other:?}"),
    }
}

#[test]
fn binary_malformed_inputs_error() {
    assert!(matches!(parse_binary(b"short"), Err(FormatError::Binary(_))));
    let mut bad = binary_header(0, 0);
    bad[0] = b'X';
    assert!(matches!(parse_binary(&bad), Err(FormatError::Binary(_))));

    // Truncated chunk header/payload
    let mut trunc = binary_header(0, 0);
    trunc.extend_from_slice(b"META");
    trunc.extend_from_slice(&0u32.to_le_bytes());
    assert!(matches!(parse_binary(&trunc), Err(FormatError::Binary(_))));

    // Bad magic through load_place-like path
    assert!(matches!(
        parse_binary_file(b"<roblox>\xff\xfe"),
        Err(FormatError::Binary(_))
    ));
}

#[test]
fn binary_data_model_maps_to_root_and_refs_resolve() {
    let mut data = binary_header(2, 2);

    // INST 1: DataModel referent 1
    let mut inst = Vec::new();
    inst.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut inst, "DataModel");
    inst.push(0);
    inst.extend_from_slice(&1u32.to_le_bytes());
    inst.extend_from_slice(&1i32.to_le_bytes());
    push_chunk(&mut data, b"INST", &inst, None);

    // INST 2: Folder referent 2
    let mut inst2 = Vec::new();
    inst2.extend_from_slice(&2u32.to_le_bytes());
    push_string(&mut inst2, "Folder");
    inst2.push(0);
    inst2.extend_from_slice(&1u32.to_le_bytes());
    inst2.extend_from_slice(&2i32.to_le_bytes());
    push_chunk(&mut data, b"INST", &inst2, None);

    // PROP DataModel.Name = "BinaryPlace"
    let mut prop = Vec::new();
    prop.extend_from_slice(&1u32.to_le_bytes());
    push_string(&mut prop, "Name");
    prop.push(0x01);
    push_string(&mut prop, "BinaryPlace");
    push_chunk(&mut data, b"PROP", &prop, None);

    // PROP Folder.Target = Ref to referent 1
    let mut prop_ref = Vec::new();
    prop_ref.extend_from_slice(&2u32.to_le_bytes());
    push_string(&mut prop_ref, "Target");
    prop_ref.push(0x12);
    prop_ref.extend_from_slice(&1i32.to_le_bytes());
    push_chunk(&mut data, b"PROP", &prop_ref, None);

    // PRNT: folder 2 -> root -1
    let mut prnt = Vec::new();
    prnt.extend_from_slice(&0u32.to_le_bytes());
    prnt.extend_from_slice(&1u32.to_le_bytes());
    prnt.extend_from_slice(&2i32.to_le_bytes());
    prnt.extend_from_slice(&(-1i32).to_le_bytes());
    push_chunk(&mut data, b"PRNT", &prnt, None);
    end_chunk(&mut data);

    let scene = parse_binary(&data).unwrap();
    assert_eq!(scene.get(scene.root).unwrap().name, "BinaryPlace");
    let folder = scene.find_child(scene.root, "Folder").unwrap();
    let target = scene.get_property(folder, "Target").unwrap();
    assert_eq!(target, &Value::Instance(scene.root));
}

#[test]
fn cframe_and_udim2_helpers_roundtrip_xml() {
    let mut scene = Scene::new();
    let folder = scene.create("Folder", "F", Some(scene.root));
    let cf = CFrame::new(Vector3::new(11.0, 22.0, 33.0));
    scene.set_property(folder, "CFrame", cframe_to_value(cf));
    scene.set_property(folder, "Bounds", udim2_to_value(UDim2::new(0.25, 5, 0.75, -5)));
    let xml = write_xml(&scene);
    let parsed = parse_xml(&xml).unwrap();
    let f = parsed.find_child(parsed.root, "F").unwrap();
    assert_eq!(parsed.get_cframe(f).unwrap().position, Vector3::new(11.0, 22.0, 33.0));
    assert_eq!(
        rbx_core::udim2_from_value(parsed.get_property(f, "Bounds").unwrap()).unwrap(),
        UDim2::new(0.25, 5, 0.75, -5)
    );
}
