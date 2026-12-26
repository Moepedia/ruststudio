//! Regenerate the bundled metadata artifacts from a local Roblox Studio
//! extraction:
//!
//! ```text
//! cargo run -p rbx-reflect --example gen_data -- \
//!   <ReflectionMetadata.xml> <SystemMenu.xml> <StartPageSystemMenu.xml> \
//!   <ComponentTypes.d.luau> crates/rbx-reflect/data
//! ```
//!
//! Output is compact, deterministic JSON (struct field order + source order).

use std::env;
use std::fs;
use std::path::Path;

use rbx_reflect::{parse_component_types, MenuSchema, ReflectionDatabase};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 6 {
        eprintln!(
            "usage: gen_data <ReflectionMetadata.xml> <SystemMenu.xml> \
             <StartPageSystemMenu.xml> <ComponentTypes.d.luau> <out_dir>"
        );
        std::process::exit(2);
    }
    let reflection_xml = fs::read_to_string(&args[1]).expect("read ReflectionMetadata.xml");
    let system_menu = fs::read_to_string(&args[2]).expect("read SystemMenu.xml");
    let start_menu = fs::read_to_string(&args[3]).expect("read StartPageSystemMenu.xml");
    let component_luau = fs::read_to_string(&args[4]).expect("read ComponentTypes.d.luau");
    let out_dir = Path::new(&args[5]);
    fs::create_dir_all(out_dir).expect("create data dir");

    let db = ReflectionDatabase::from_xml(&reflection_xml).expect("parse ReflectionMetadata.xml");
    let db_json = db.to_json();
    fs::write(out_dir.join("reflection_schema.json"), &db_json).expect("write reflection schema");

    let menus = MenuSchema::from_xml_documents(&[
        (Some("SystemMenu.xml"), &system_menu),
        (Some("StartPageSystemMenu.xml"), &start_menu),
    ])
    .expect("parse menu XML");
    let menu_json = menus.to_json();
    fs::write(out_dir.join("menu_schema.json"), &menu_json).expect("write menu schema");

    let types = parse_component_types(&component_luau);
    let types_json = serde_json::to_string(&types).expect("serialize component types");
    fs::write(out_dir.join("component_types.json"), &types_json)
        .expect("write component types");

    println!(
        "classes={} enums={} enum_items={} members={} actions={} menus={} component_types={}",
        db.class_count(),
        db.enum_count(),
        db.enum_item_count(),
        db.member_count(),
        menus.actions().len(),
        menus.menus().len(),
        types.len()
    );
    println!(
        "bytes: reflection={} menu={} component_types={}",
        db_json.len(),
        menu_json.len(),
        types_json.len()
    );
}
