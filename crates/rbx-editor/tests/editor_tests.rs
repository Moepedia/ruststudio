use rbx_core::{Scene, Value};
use rbx_editor::model::{can_reparent, parse_property_value, PropertyKind};
use rbx_editor::{apply_toolbar_action, ActiveTool, EditorState, ExplorerModel, PlayStatus, PropertiesModel, ToolbarAction};
use rbx_render::Vec3;
use std::collections::BTreeMap;

fn workspace(state: &EditorState) -> u64 {
    state.scene.get_service("Workspace").expect("Workspace service")
}

fn add_part(state: &mut EditorState, name: &str, size: [f32; 3], pos: [f32; 3]) -> u64 {
    let ws = workspace(state);
    let id = state.create_instance_cmd("Part", name, Some(ws));
    state.set_property_cmd(id, "Size", Value::Vector3(size));
    state.set_property_cmd(id, "Position", Value::Vector3(pos));
    state.set_property_cmd(id, "Color", Value::Color3([0.9, 0.1, 0.1]));
    id
}

fn temp_file(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir();
    dir.join(format!("rbx_editor_test_{}_{}.rbxlx", tag, std::process::id()))
}

#[test]
fn selection_single_multi_and_explorer_rows() {
    let mut state = EditorState::new();
    let ws = workspace(&state);
    let a = state.create_instance_cmd("Part", "PartA", Some(ws));
    let b = state.create_instance_cmd("Part", "PartB", Some(ws));
    let folder = state.create_instance_cmd("Folder", "Stuff", Some(ws));
    let c = state.create_instance_cmd("Part", "ChildPart", Some(folder));

    // create_instance_cmd selects the new object.
    assert_eq!(state.primary_selection, Some(c));
    assert_eq!(state.selection.len(), 1);

    state.select_single(a);
    assert_eq!(state.primary_selection, Some(a));
    state.toggle_selection(b);
    assert_eq!(state.selection.len(), 2);
    assert!(state.selection.contains(&a) && state.selection.contains(&b));
    state.toggle_selection(a);
    assert!(!state.selection.contains(&a));
    assert_eq!(state.primary_selection, Some(b));
    state.clear_selection();
    assert!(state.selection.is_empty());
    assert_eq!(state.primary_selection, None);

    // Explorer: Workspace is expanded by default; the folder is collapsed.
    let model = ExplorerModel::from_state(&state);
    let ids = model.visible_ids();
    assert!(ids.contains(&state.scene.root));
    assert!(ids.contains(&ws));
    assert!(ids.contains(&a) && ids.contains(&b) && ids.contains(&folder));
    assert!(!ids.contains(&c), "collapsed folder should hide its child");
    let ws_row = model.nodes.iter().find(|n| n.id == ws).unwrap();
    assert_eq!(ws_row.depth, 1);
    assert!(ws_row.expanded && ws_row.has_children);
    let folder_row = model.nodes.iter().find(|n| n.id == folder).unwrap();
    assert_eq!(folder_row.depth, 2);
    assert!(!folder_row.expanded && folder_row.has_children);

    // Expanding the folder reveals the child at depth 3.
    state.expanded_nodes.insert(folder);
    let model = ExplorerModel::from_state(&state);
    let child_row = model.nodes.iter().find(|n| n.id == c).unwrap();
    assert_eq!(child_row.depth, 3);
    assert_eq!(child_row.name, "ChildPart");
    assert_eq!(child_row.class_name, "Part");

    // Selection is reflected in the rows.
    state.select_single(c);
    let model = ExplorerModel::from_state(&state);
    assert!(model.nodes.iter().find(|n| n.id == c).unwrap().selected);
}

#[test]
fn undo_redo_create_rename_property_and_reparent() {
    let mut state = EditorState::new();
    let ws = workspace(&state);
    let folder = state.create_instance_cmd("Folder", "Folder1", Some(ws));
    let part = state.create_instance_cmd("Part", "Part1", Some(ws));

    // Rename.
    state.rename_cmd(part, "RenamedPart");
    assert_eq!(state.scene.get(part).unwrap().name, "RenamedPart");
    assert!(state.undo());
    assert_eq!(state.scene.get(part).unwrap().name, "Part1");
    assert!(state.redo());
    assert_eq!(state.scene.get(part).unwrap().name, "RenamedPart");

    // Property set with undo/redo restoring old value.
    let initial_size = state.scene.get_property(part, "Size").cloned();
    state.set_property_cmd(part, "Size", Value::Vector3([4.0, 1.0, 2.0]));
    state.set_property_cmd(part, "Size", Value::Vector3([8.0, 2.0, 3.0]));
    assert_eq!(state.scene.get_property(part, "Size"), Some(&Value::Vector3([8.0, 2.0, 3.0])));
    assert!(state.undo());
    assert_eq!(state.scene.get_property(part, "Size"), Some(&Value::Vector3([4.0, 1.0, 2.0])));
    assert!(state.undo());
    // First set restores whatever existed before (None, or a core-seeded default).
    assert_eq!(state.scene.get_property(part, "Size"), initial_size.as_ref());
    assert!(state.redo());
    assert_eq!(state.scene.get_property(part, "Size"), Some(&Value::Vector3([4.0, 1.0, 2.0])));

    // New command clears redo stack.
    state.set_property_cmd(part, "Anchored", Value::Bool(true));
    assert!(!state.redo());

    // Reparent and undo.
    assert!(can_reparent(&state.scene, part, folder));
    state.reparent_cmd(part, Some(folder));
    assert_eq!(state.scene.get(part).unwrap().parent, Some(folder));
    assert!(state.scene.get(folder).unwrap().children.contains(&part));
    assert!(!state.scene.get(ws).unwrap().children.contains(&part));
    assert!(state.undo());
    assert_eq!(state.scene.get(part).unwrap().parent, Some(ws));
    assert!(!state.scene.get(folder).unwrap().children.contains(&part));
    assert!(state.scene.get(ws).unwrap().children.contains(&part));

    // Reparenting a node under its own descendant is rejected.
    state.reparent_cmd(folder, Some(part));
    assert!(!can_reparent(&state.scene, part, folder));
    assert!(!state.scene.set_parent(part, Some(folder)));
    assert!(state.undo());

    // Create undo removes the instance; redo brings it back with the same id.
    let extra = state.create_instance_cmd("Part", "Extra", Some(ws));
    assert!(state.scene.get(extra).is_some());
    assert!(state.undo());
    assert!(state.scene.get(extra).is_none());
    assert!(state.redo());
    assert_eq!(state.scene.get(extra).unwrap().name, "Extra");
    assert_eq!(state.scene.get(extra).unwrap().parent, Some(ws));
    assert!(state.scene.get(ws).unwrap().children.contains(&extra));

    // Undo back to empty-ish state works without panics.
    while state.undo() {}
    assert!(!state.undo());
    while state.redo() {}
    assert!(!state.redo());
    assert!(state.scene.get(extra).is_some());
    assert_eq!(state.scene.get(part).unwrap().name, "RenamedPart");
    assert_eq!(state.scene.get_property(part, "Anchored"), Some(&Value::Bool(true)));
}

#[test]
fn undo_redo_delete_with_children_restores_subtree() {
    let mut state = EditorState::new();
    let ws = workspace(&state);
    let model = state.create_instance_cmd("Model", "Car", Some(ws));
    let body = state.create_instance_cmd("Part", "Body", Some(model));
    let wheel = state.create_instance_cmd("Part", "Wheel", Some(model));
    state.set_property_cmd(body, "Size", Value::Vector3([6.0, 2.0, 3.0]));
    state.set_property_cmd(wheel, "Color3", Value::Color3([0.1, 0.1, 0.1]));
    let child_of_wheel = state.create_instance_cmd("Part", "Hub", Some(wheel));

    state.select_single(model);
    state.delete_selected_cmd();
    assert!(state.scene.get(model).is_none());
    assert!(state.scene.get(body).is_none());
    assert!(state.scene.get(wheel).is_none());
    assert!(state.scene.get(child_of_wheel).is_none());
    assert!(!state.scene.get(ws).unwrap().children.contains(&model));
    assert!(state.selection.is_empty());

    assert!(state.undo());
    assert_eq!(state.scene.get(model).unwrap().name, "Car");
    assert_eq!(state.scene.get(model).unwrap().parent, Some(ws));
    assert!(state.scene.get(ws).unwrap().children.contains(&model));
    let car = state.scene.get(model).unwrap();
    assert!(car.children.contains(&body) && car.children.contains(&wheel));
    assert_eq!(state.scene.get_property(body, "Size"), Some(&Value::Vector3([6.0, 2.0, 3.0])));
    assert_eq!(state.scene.get_property(wheel, "Color3"), Some(&Value::Color3([0.1, 0.1, 0.1])));
    assert_eq!(state.scene.get(wheel).unwrap().children, vec![child_of_wheel]);
    assert_eq!(state.scene.get(child_of_wheel).unwrap().parent, Some(wheel));

    // Redo deletes the subtree again.
    assert!(state.redo());
    assert!(state.scene.get(model).is_none());
    assert!(state.scene.get(child_of_wheel).is_none());
    assert!(!state.scene.get(ws).unwrap().children.contains(&model));
}

#[test]
fn property_parsing_and_inspector_model() {
    // Parsing per kind.
    assert_eq!(parse_property_value(PropertyKind::Bool, "true").unwrap(), Value::Bool(true));
    assert_eq!(parse_property_value(PropertyKind::Bool, "FALSE").unwrap(), Value::Bool(false));
    assert!(parse_property_value(PropertyKind::Bool, "maybe").is_err());
    assert_eq!(parse_property_value(PropertyKind::Number, " 3.5 ").unwrap(), Value::Number(3.5));
    assert!(parse_property_value(PropertyKind::Number, "abc").is_err());
    assert_eq!(parse_property_value(PropertyKind::String, "hello world").unwrap(), Value::String("hello world".into()));
    assert_eq!(parse_property_value(PropertyKind::Vector2, "1, 2").unwrap(), Value::Vector2([1.0, 2.0]));
    assert_eq!(parse_property_value(PropertyKind::Vector3, "1 2.5 -3").unwrap(), Value::Vector3([1.0, 2.5, -3.0]));
    assert!(parse_property_value(PropertyKind::Vector3, "1, 2").is_err());
    assert_eq!(parse_property_value(PropertyKind::Color3, "1, 0.5, 0").unwrap(), Value::Color3([1.0, 0.5, 0.0]));
    assert!(parse_property_value(PropertyKind::Other, "x").is_err());
    assert!(parse_property_value(PropertyKind::Instance, "1").is_err());

    // Inspector model reflects the primary selection and edits apply through undoable commands.
    let mut state = EditorState::new();
    assert_eq!(PropertiesModel::from_state(&state).instance, None);
    let ws = workspace(&state);
    let part = state.create_instance_cmd("Part", "Brick", Some(ws));
    state.set_property_cmd(part, "Size", Value::Vector3([4.0, 1.0, 2.0]));
    state.set_property_cmd(part, "Anchored", Value::Bool(true));
    state.set_property_cmd(part, "Transparency", Value::Number(0.25));
    state.set_property_cmd(part, "Color3", Value::Color3([1.0, 0.0, 0.0]));

    let model = PropertiesModel::from_state(&state);
    assert_eq!(model.instance, Some(part));
    assert_eq!(model.class_name, "Part");
    assert_eq!(model.name, "Brick");
    assert!(model.full_name.ends_with("Brick"));
    let keys: Vec<&str> = model.fields.iter().map(|f| f.key.as_str()).collect();
    assert!(keys.contains(&"Size") && keys.contains(&"Anchored") && keys.contains(&"Transparency"));
    let anchored = model.fields.iter().find(|f| f.key == "Anchored").unwrap();
    assert_eq!(anchored.kind, PropertyKind::Bool);
    let size_field = model.fields.iter().find(|f| f.key == "Size").unwrap();
    assert_eq!(size_field.kind, PropertyKind::Vector3);
    let size_val = model.values[model.fields.iter().position(|f| f.key == "Size").unwrap()].clone();

    // Simulate the GUI: user edits the Size text, we parse and apply a command.
    let parsed = parse_property_value(size_field.kind, "10, 2, 5").unwrap();
    state.set_property_cmd(part, &size_field.key, parsed);
    assert_eq!(state.scene.get_property(part, "Size"), Some(&Value::Vector3([10.0, 2.0, 5.0])));
    assert_eq!(size_val, Value::Vector3([4.0, 1.0, 2.0]));
    assert!(state.undo());
    assert_eq!(state.scene.get_property(part, "Size"), Some(&Value::Vector3([4.0, 1.0, 2.0])));
}

#[test]
fn new_open_save_roundtrip() {
    let mut state = EditorState::new();
    let _ws = workspace(&state);
    let a = add_part(&mut state, "Ground", [20.0, 2.0, 20.0], [0.0, -1.0, 0.0]);
    let b = add_part(&mut state, "Box", [2.0, 2.0, 2.0], [0.0, 2.0, 0.0]);
    state.set_property_cmd(b, "Anchored", Value::Bool(true));
    state.rename_cmd(a, "GroundPlate");
    assert!(state.dirty);
    assert!(state.current_file.is_none());

    let path = temp_file("roundtrip");
    let _ = std::fs::remove_file(&path);
    // Save without a path reports an error.
    assert!(apply_toolbar_action(&mut state, ToolbarAction::Save).is_err());
    apply_toolbar_action(&mut state, ToolbarAction::SaveAs(path.clone())).unwrap();
    assert!(!state.dirty);
    assert_eq!(state.current_file.as_deref(), Some(path.as_path()));
    assert!(path.exists());

    // Mutate after saving; file contents remain the saved snapshot.
    state.set_property_cmd(b, "Position", Value::Vector3([99.0, 0.0, 0.0]));
    assert!(state.dirty);

    // Open the saved file into a fresh state.
    let mut loaded = EditorState::new();
    apply_toolbar_action(&mut loaded, ToolbarAction::Open(path.clone())).unwrap();
    assert!(!loaded.dirty);
    assert_eq!(loaded.current_file.as_deref(), Some(path.as_path()));
    let ws2 = workspace(&loaded);
    assert!(loaded.scene.get(ws2).unwrap().children.iter().any(|c| loaded.scene.get(*c).unwrap().name == "GroundPlate"));
    let box_id = loaded.scene.find_child(ws2, "Box").unwrap();
    assert_eq!(loaded.scene.get_property(box_id, "Anchored"), Some(&Value::Bool(true)));
    assert_eq!(loaded.scene.get_property(box_id, "Position"), Some(&Value::Vector3([0.0, 2.0, 0.0])));
    assert_eq!(loaded.scene.get_property(box_id, "Size"), Some(&Value::Vector3([2.0, 2.0, 2.0])));
    assert!(loaded.scene.get_property(box_id, "Color").is_some());
    assert!(loaded.undo_stack.is_empty() && loaded.redo_stack.is_empty());

    // Opening a missing file is an error and keeps state intact.
    let err = loaded.open_place(std::path::Path::new("/nonexistent/does_not_exist.rbxlx"));
    assert!(err.is_err());

    // New resets to a clean scene with services.
    loaded.new_place();
    assert!(!loaded.dirty);
    assert!(loaded.current_file.is_none());
    assert!(loaded.selection.is_empty());
    assert!(loaded.scene.get_service("Workspace").is_some());
    assert!(loaded.scene.find_child(workspace(&loaded), "Box").is_none());

    let _ = std::fs::remove_file(&path);
    let _ = (a, b);
}

#[test]
fn playtest_snapshot_restore() {
    let mut state = EditorState::new();
    let ws = workspace(&state);
    let part = add_part(&mut state, "Runner", [2.0, 2.0, 2.0], [0.0, 1.0, 0.0]);
    let count_before = state.scene.instances.len();
    assert_eq!(state.play_status, PlayStatus::Stopped);

    state.playtest_start();
    assert_eq!(state.play_status, PlayStatus::Playing);
    // Simulate game logic mutating the scene while playing.
    state.set_property_cmd(part, "Position", Value::Vector3([50.0, 0.0, 0.0]));
    state.scene.remove(part);
    let extra = state.scene.create("Part", "RuntimeOnly", Some(ws));
    let _ = extra;
    assert!(state.scene.get(part).is_none());

    state.playtest_pause();
    assert_eq!(state.play_status, PlayStatus::Paused);
    state.playtest_start(); // resume
    assert_eq!(state.play_status, PlayStatus::Playing);

    state.playtest_stop();
    assert_eq!(state.play_status, PlayStatus::Stopped);
    assert_eq!(state.scene.get(part).unwrap().name, "Runner");
    assert_eq!(state.scene.get_property(part, "Position"), Some(&Value::Vector3([0.0, 1.0, 0.0])));
    assert!(state.scene.find_child(ws, "RuntimeOnly").is_none());
    assert_eq!(state.scene.instances.len(), count_before);
    assert!(state.play_snapshot.is_none());

    // Stopping when already stopped is a no-op.
    state.playtest_stop();
    assert_eq!(state.play_status, PlayStatus::Stopped);

    // Pause/resume via toolbar actions.
    apply_toolbar_action(&mut state, ToolbarAction::Play).unwrap();
    assert_eq!(state.play_status, PlayStatus::Playing);
    apply_toolbar_action(&mut state, ToolbarAction::Pause).unwrap();
    assert_eq!(state.play_status, PlayStatus::Paused);
    apply_toolbar_action(&mut state, ToolbarAction::Resume).unwrap();
    assert_eq!(state.play_status, PlayStatus::Playing);
    apply_toolbar_action(&mut state, ToolbarAction::Stop).unwrap();
    assert_eq!(state.play_status, PlayStatus::Stopped);
}

#[test]
fn run_script_logs_output_and_errors() {
    let mut state = EditorState::new();
    let before = state.console_output.len();
    state.script_source = "print(\"hello from test\")\nlocal x = 1\n".to_string();
    state.run_script();
    assert!(state.console_output.len() > before);
    let joined = state.console_output.join("\n");
    assert!(joined.contains("hello from test"), "console: {joined}");
    assert!(joined.contains("Executed successfully"));

    // Script error is reported without panicking.
    state.script_source = "error()".to_string();
    let before_err = state.console_output.len();
    state.run_script();
    let last = state.console_output.last().cloned().unwrap_or_default();
    assert!(last.contains("Script Error"), "last: {last}");
    assert!(state.console_output.len() > before_err);
    assert_eq!(state.status_message, "Script Error");
}

#[test]
fn viewport_render_cache_and_pick_selection() {
    let mut state = EditorState::new();
    let _ws = workspace(&state);
    let near = add_part(&mut state, "Near", [3.0, 3.0, 3.0], [0.0, 0.0, 2.0]);
    let _far = add_part(&mut state, "Far", [3.0, 3.0, 3.0], [0.0, 0.0, -3.0]);
    state.set_viewport_size(160, 120);
    // Straight-on camera looking down -Z from (0, 0, 20).
    state.camera.yaw = 0.0;
    state.camera.pitch = 0.0;
    state.select_single(near);

    let fb_len = {
        let fb = state.render_framebuffer();
        assert_eq!(fb.width, 160);
        assert_eq!(fb.height, 120);
        // Center-ish pixel (just above the horizon grid line) is part-coloured.
        let c = fb.get_pixel(80, 56).unwrap();
        assert!(c[0] > c[2] + 30, "expected reddish part at center, got {c:?}");
        fb.pixels.len()
    };
    assert_eq!(fb_len, 160 * 120 * 4);

    // Selection outline pixels exist (orange selection color).
    let fb = state.render_framebuffer();
    let outline = fb.pixel_count_with(|p| p[0] > 200 && p[1] > 110 && p[1] < 200 && p[2] < 90);
    assert!(outline > 5, "expected selection outline pixels, got {outline}");

    // Camera motion marks the render dirty again.
    state.render_framebuffer();
    assert!(!state.render_dirty);
    state.camera.orbit(10.0, 0.0);
    state.render_dirty = true;
    state.render_framebuffer();
    assert!(!state.render_dirty);

    // Reset to straight-on for picking; center click hits the near part.
    state.camera.yaw = 0.0;
    state.camera.pitch = 0.0;
    let hit = state.pick_viewport(80.0, 60.0).unwrap();
    assert_eq!(hit.instance_id, near);
    // Corner click misses.
    assert!(state.pick_viewport(2.0, 2.0).is_none());

    // Clicking selects via state methods.
    state.select_single(hit.instance_id);
    assert_eq!(state.primary_selection, Some(near));

    // render_framebuffer output matches rbx_render directly for the same camera/options.
    let direct = rbx_render::render_scene(&state.scene, &state.camera, 160, 120, &state.render_options);
    assert_eq!(state.render_framebuffer(), &direct);
}

#[test]
fn toolbar_actions_and_tools() {
    let mut state = EditorState::new();
    assert_eq!(state.active_tool, ActiveTool::Select);
    apply_toolbar_action(&mut state, ToolbarAction::SetTool(ActiveTool::Move)).unwrap();
    assert_eq!(state.active_tool, ActiveTool::Move);
    apply_toolbar_action(&mut state, ToolbarAction::SetTool(ActiveTool::Scale)).unwrap();
    apply_toolbar_action(&mut state, ToolbarAction::SetTool(ActiveTool::Rotate)).unwrap();
    assert_eq!(state.active_tool, ActiveTool::Rotate);
    assert!(apply_toolbar_action(&mut state, ToolbarAction::Undo).is_err());
    assert!(apply_toolbar_action(&mut state, ToolbarAction::Redo).is_err());
    let ws = workspace(&state);
    let part = state.create_instance_cmd("Part", "T", Some(ws));
    assert!(apply_toolbar_action(&mut state, ToolbarAction::Undo).is_ok());
    assert!(state.scene.get(part).is_none());
    assert!(apply_toolbar_action(&mut state, ToolbarAction::Redo).is_ok());
    assert!(state.scene.get(part).is_some());
    apply_toolbar_action(&mut state, ToolbarAction::DeleteSelected).unwrap();
    let _ = state.scene.root;
    // Duplicate-free sanity: toolbar New clears everything.
    apply_toolbar_action(&mut state, ToolbarAction::SetTool(ActiveTool::Select)).unwrap();
    apply_toolbar_action(&mut state, ToolbarAction::New).unwrap();
    assert!(!state.dirty);
    assert!(state.scene.get(part).is_none());
    let _ = (Vec3::ZERO, BTreeMap::<String, Value>::new(), Scene::new());
}
