//! Optional native desktop GUI (feature `gui`) built with `eframe`/`egui`.
//!
//! Layout: top toolbar, left Explorer, center software-rendered viewport (texture),
//! right Properties inspector, bottom Output/Console + Lua script editor.
//! All scene logic lives in `EditorState`; this module only renders and dispatches input.

use crate::model::{
    apply_toolbar_action, format_property_value, parse_property_value, ExplorerModel,
    PropertiesModel, PropertyKind, ToolbarAction,
};
use crate::state::{ActiveTool, Command, EditorState, PlayStatus};
use eframe::egui;
use rbx_core::Value;
use rbx_render::{Mat3, Vec3};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    Console,
    Script,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileDialogKind {
    Open,
    SaveAs,
}

#[derive(Clone)]
struct FileDialog {
    kind: FileDialogKind,
    path: String,
}

fn class_color(class_name: &str) -> egui::Color32 {
    match class_name {
        "Part" | "WedgePart" | "MeshPart" | "SpawnLocation" | "Seat" => {
            egui::Color32::from_rgb(150, 196, 255)
        }
        "Folder" | "Model" => egui::Color32::from_rgb(240, 200, 110),
        "Script" | "LocalScript" | "ModuleScript" => egui::Color32::from_rgb(140, 220, 150),
        "Workspace" | "Players" | "Lighting" | "ReplicatedStorage" | "ServerScriptService"
        | "ServerStorage" | "StarterGui" | "StarterPlayer" => {
            egui::Color32::from_rgb(180, 190, 205)
        }
        _ => egui::Color32::from_rgb(210, 214, 222),
    }
}

/// Parse an arbitrary "Name = Value" entry from the Properties panel.
/// Heuristic: bool -> number -> "a, b" Vector2 -> "a, b, c" Vector3 -> string.
fn parse_generic_value(key: &str, text: &str) -> Value {
    let t = text.trim();
    if t.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if t.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }
    if let Ok(n) = t.parse::<f64>() {
        return Value::Number(n);
    }
    let parts: Vec<&str> = t.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if parts.len() == 3 {
        if let (Ok(a), Ok(b), Ok(c)) = (
            parts[0].parse::<f32>(),
            parts[1].parse::<f32>(),
            parts[2].parse::<f32>(),
        ) {
            if key.starts_with("Color3") {
                return Value::Color3([a, b, c]);
            }
            return Value::Vector3([a, b, c]);
        }
    }
    if parts.len() == 2 {
        if let (Ok(a), Ok(b)) = (parts[0].parse::<f32>(), parts[1].parse::<f32>()) {
            return Value::Vector2([a, b]);
        }
    }
    Value::String(text.to_string())
}


const CF_R_KEYS: [&str; 9] = ["R00", "R01", "R02", "R10", "R11", "R12", "R20", "R21", "R22"];

fn map_f32(m: &BTreeMap<String, Value>, key: &str, default: f32) -> f32 {
    match m.get(key) {
        Some(Value::Number(n)) => *n as f32,
        _ => default,
    }
}

fn cframe_rotation(m: &BTreeMap<String, Value>) -> Mat3 {
    let defaults = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut a = [0.0f32; 9];
    for (i, key) in CF_R_KEYS.iter().enumerate() {
        a[i] = map_f32(m, key, defaults[i]);
    }
    Mat3::from_array(a)
}

fn populate_demo(state: &mut EditorState) {
    let Some(ws) = state.scene.get_service("Workspace") else { return };
    let items: [(&str, &str, [f32; 3], [f32; 3], [f32; 3]); 6] = [
        ("Baseplate", "Part", [64.0, 2.0, 64.0], [0.0, -1.0, 0.0], [0.36, 0.38, 0.42]),
        ("RedCube", "Part", [4.0, 4.0, 4.0], [-5.0, 2.0, 0.0], [0.82, 0.18, 0.16]),
        ("BlueCube", "Part", [4.0, 4.0, 4.0], [0.0, 2.0, 0.0], [0.16, 0.38, 0.82]),
        ("GreenCube", "Part", [4.0, 4.0, 4.0], [5.0, 2.0, 0.0], [0.18, 0.68, 0.32]),
        ("SpawnLocation", "SpawnLocation", [6.0, 1.0, 6.0], [0.0, 0.5, 5.0], [0.55, 0.55, 0.58]),
        ("TallPillar", "Part", [2.0, 8.0, 2.0], [-5.0, 4.0, -6.0], [0.85, 0.65, 0.2]),
    ];
    for (name, class, size, pos, color) in items {
        let id = state.create_instance_cmd(class, name, Some(ws));
        state.set_property_cmd(id, "Size", Value::Vector3(size));
        state.set_property_cmd(id, "Position", Value::Vector3(pos));
        state.set_property_cmd(id, "Color", Value::Color3(color));
        state.set_property_cmd(id, "Anchored", Value::Bool(true));
    }
    state.undo_stack.clear();
    state.redo_stack.clear();
    state.clear_selection();
    state.camera.focus(Vec3::new(0.0, 1.0, 0.0), Some(26.0));
    state.dirty = false;
    state.render_dirty = true;
    state
        .console_output
        .push("[Editor] Demo place loaded. LMB orbit, RMB pan, scroll zoom, click to select.".into());
}

pub struct EditorApp {
    state: EditorState,
    texture: Option<egui::TextureHandle>,
    tex_size: (usize, usize),
    bottom_tab: BottomTab,
    dialog: Option<FileDialog>,
    dialog_error: Option<String>,
    name_edit: String,
    fields_for: Option<u64>,
    fields_version: u64,
    fields_initialized: bool,
    prop_edits: HashMap<(u64, String), String>,
    new_prop_key: String,
    new_prop_value: String,
}

impl EditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        cc.egui_ctx.set_style(style);

        let mut state = EditorState::new();
        populate_demo(&mut state);
        state.render_options.wireframe = true;
        EditorApp {
            state,
            texture: None,
            tex_size: (0, 0),
            bottom_tab: BottomTab::Console,
            dialog: None,
            dialog_error: None,
            name_edit: String::new(),
            fields_for: None,
            fields_version: 0,
            fields_initialized: false,
            prop_edits: HashMap::new(),
            new_prop_key: String::new(),
            new_prop_value: String::new(),
        }
    }

    fn do_action(&mut self, action: ToolbarAction) {
        if let Err(e) = apply_toolbar_action(&mut self.state, action) {
            self.state.console_output.push(format!("[Editor] {}", e));
            self.state.status_message = e;
        }
    }

    fn open_dialog(&mut self, kind: FileDialogKind) {
        let default_path = self
            .state
            .current_file
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "place.rbxlx".to_string());
        self.dialog = Some(FileDialog { kind, path: default_path });
        self.dialog_error = None;
    }

    /// Keep text-edit buffers in sync with the selected instance and scene version.
    fn sync_fields(&mut self) {
        let sel = self.state.primary_selection;
        let ver = self.state.scene.version;
        if self.fields_initialized && self.fields_for == sel && self.fields_version == ver {
            return;
        }
        self.fields_initialized = true;
        self.fields_for = sel;
        self.fields_version = ver;
        self.prop_edits.clear();
        self.name_edit = sel
            .and_then(|id| self.state.scene.get(id))
            .map(|i| i.name.clone())
            .unwrap_or_default();
        if let Some(id) = sel {
            if let Some(inst) = self.state.scene.get(id) {
                for (k, v) in &inst.properties {
                    self.prop_edits.insert((id, k.clone()), format_property_value(v));
                }
            }
        }
    }

    fn selected_parts(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self
            .state
            .selection
            .iter()
            .copied()
            .filter(|id| {
                self.state
                    .scene
                    .get(*id)
                    .map(|i| rbx_render::is_part_class(&i.class_name))
                    .unwrap_or(false)
            })
            .collect();
        ids.sort_unstable();
        ids
    }

    fn push_commands(&mut self, cmds: Vec<Command>) {
        if cmds.is_empty() {
            return;
        }
        let cmd = if cmds.len() == 1 {
            cmds.into_iter().next().unwrap()
        } else {
            Command::Batch(cmds)
        };
        self.state.execute_command(cmd);
    }

    fn nudge_move(&mut self, delta: Vec3) {
        let mut cmds = vec![];
        for id in self.selected_parts() {
            let Some(inst) = self.state.scene.get(id) else { continue };
            let old_position = inst.properties.get("Position").cloned();
            let old_cframe = inst.properties.get("CFrame").cloned();
            let cur = match &old_position {
                Some(Value::Vector3(a)) => Vec3::from_array(*a),
                _ => match &old_cframe {
                    Some(Value::Map(m)) => Vec3::new(
                        map_f32(m, "X", 0.0),
                        map_f32(m, "Y", 0.0),
                        map_f32(m, "Z", 0.0),
                    ),
                    _ => Vec3::ZERO,
                },
            };
            let nv = cur + delta;
            cmds.push(Command::SetProperty {
                id,
                key: "Position".to_string(),
                old_val: old_position,
                new_val: Value::Vector3(nv.to_array()),
            });
            // Keep the canonical Roblox "CFrame" position in sync.
            if let Some(Value::Map(m)) = old_cframe {
                let mut nm = m.clone();
                nm.insert("X".to_string(), Value::Number(nv.x as f64));
                nm.insert("Y".to_string(), Value::Number(nv.y as f64));
                nm.insert("Z".to_string(), Value::Number(nv.z as f64));
                cmds.push(Command::SetProperty {
                    id,
                    key: "CFrame".to_string(),
                    old_val: Some(Value::Map(m)),
                    new_val: Value::Map(nm),
                });
            }
        }
        self.push_commands(cmds);
    }

    fn nudge_scale(&mut self, axis: usize, factor: f32) {
        let mut cmds = vec![];
        for id in self.selected_parts() {
            let Some(inst) = self.state.scene.get(id) else { continue };
            let old_val = inst.properties.get("Size").cloned();
            let mut cur = match &old_val {
                Some(Value::Vector3(a)) => Vec3::from_array(*a),
                _ => Vec3::new(4.0, 1.0, 2.0),
            };
            match axis {
                0 => cur.x = (cur.x * factor).max(0.05),
                1 => cur.y = (cur.y * factor).max(0.05),
                _ => cur.z = (cur.z * factor).max(0.05),
            }
            cmds.push(Command::SetProperty {
                id,
                key: "Size".to_string(),
                old_val,
                new_val: Value::Vector3(cur.to_array()),
            });
        }
        self.push_commands(cmds);
    }

    fn nudge_rotate(&mut self, axis: usize, degrees: f32) {
        let mut cmds = vec![];
        for id in self.selected_parts() {
            let Some(inst) = self.state.scene.get(id) else { continue };
            let old_orient = inst.properties.get("Orientation").cloned();
            let old_cframe = inst.properties.get("CFrame").cloned();
            let mut cur = match &old_orient {
                Some(Value::Vector3(a)) => Vec3::from_array(*a),
                _ => Vec3::ZERO,
            };
            match axis {
                0 => cur.x += degrees,
                1 => cur.y += degrees,
                _ => cur.z += degrees,
            }
            cmds.push(Command::SetProperty {
                id,
                key: "Orientation".to_string(),
                old_val: old_orient,
                new_val: Value::Vector3(cur.to_array()),
            });
            // Rotate the CFrame basis with the same axis rotation (world-axis pre-multiply).
            if let Some(Value::Map(m)) = old_cframe {
                let delta = match axis {
                    0 => Mat3::rotation_x(degrees),
                    1 => Mat3::rotation_y(degrees),
                    _ => Mat3::rotation_z(degrees),
                };
                let new_rot = delta.mul(cframe_rotation(&m));
                let mut nm = m.clone();
                for (i, key) in CF_R_KEYS.iter().enumerate() {
                    nm.insert(key.to_string(), Value::Number(new_rot.m[i / 3][i % 3] as f64));
                }
                cmds.push(Command::SetProperty {
                    id,
                    key: "CFrame".to_string(),
                    old_val: Some(Value::Map(m)),
                    new_val: Value::Map(nm),
                });
            }
        }
        self.push_commands(cmds);
    }

    fn insert_parent(&self) -> Option<u64> {
        if let Some(sel) = self.state.primary_selection {
            if let Some(inst) = self.state.scene.get(sel) {
                if !rbx_render::is_part_class(&inst.class_name) {
                    return Some(sel);
                }
            }
        }
        self.state.scene.get_service("Workspace").or(Some(self.state.scene.root))
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.wants_keyboard_input();
        let dialog_open = self.dialog.is_some();
        let (undo, redo, save, delete, focus, esc) = ctx.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            let shift = i.modifiers.shift;
            (
                cmd && !shift && i.key_pressed(egui::Key::Z),
                cmd && (i.key_pressed(egui::Key::Y) || (shift && i.key_pressed(egui::Key::Z))),
                cmd && i.key_pressed(egui::Key::S),
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if typing {
            return;
        }
        if !dialog_open {
            if undo {
                self.do_action(ToolbarAction::Undo);
            }
            if redo {
                self.do_action(ToolbarAction::Redo);
            }
            if save {
                self.do_action(ToolbarAction::Save);
            }
            if delete && self.state.play_status == PlayStatus::Stopped {
                self.state.delete_selected_cmd();
            }
            if focus {
                self.state.focus_on_selected();
            }
            if esc {
                self.state.clear_selection();
            }
        }
    }

    fn show_top(&mut self, ctx: &egui::Context) {
        let mut action: Option<ToolbarAction> = None;
        egui::TopBottomPanel::top("top_toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("New").clicked() {
                    action = Some(ToolbarAction::New);
                }
                if ui.button("Open…").clicked() {
                    self.open_dialog(FileDialogKind::Open);
                }
                if ui.button("Save").clicked() {
                    action = Some(ToolbarAction::Save);
                }
                if ui.button("Save As…").clicked() {
                    self.open_dialog(FileDialogKind::SaveAs);
                }
                ui.separator();
                if ui
                    .add_enabled(!self.state.undo_stack.is_empty(), egui::Button::new("Undo"))
                    .clicked()
                {
                    action = Some(ToolbarAction::Undo);
                }
                if ui
                    .add_enabled(!self.state.redo_stack.is_empty(), egui::Button::new("Redo"))
                    .clicked()
                {
                    action = Some(ToolbarAction::Redo);
                }
                ui.separator();
                let stopped = self.state.play_status == PlayStatus::Stopped;
                if ui.add_enabled(stopped, egui::Button::new("▶ Play")).clicked() {
                    action = Some(ToolbarAction::Play);
                }
                if ui
                    .add_enabled(self.state.play_status == PlayStatus::Playing, egui::Button::new("⏸ Pause"))
                    .clicked()
                {
                    action = Some(ToolbarAction::Pause);
                }
                if ui
                    .add_enabled(self.state.play_status == PlayStatus::Paused, egui::Button::new("▶ Resume"))
                    .clicked()
                {
                    action = Some(ToolbarAction::Resume);
                }
                if ui.add_enabled(!stopped, egui::Button::new("⏹ Stop")).clicked() {
                    action = Some(ToolbarAction::Stop);
                }
                ui.separator();
                for (tool, label) in [
                    (ActiveTool::Select, "Select"),
                    (ActiveTool::Move, "Move"),
                    (ActiveTool::Scale, "Scale"),
                    (ActiveTool::Rotate, "Rotate"),
                ] {
                    if ui.selectable_label(self.state.active_tool == tool, label).clicked() {
                        action = Some(ToolbarAction::SetTool(tool));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let mut wire = self.state.render_options.wireframe;
                if ui.checkbox(&mut wire, "Wireframe").changed() {
                    self.state.render_options.wireframe = wire;
                    self.state.render_dirty = true;
                }
                let mut grid = self.state.render_options.grid;
                if ui.checkbox(&mut grid, "Grid").changed() {
                    self.state.render_options.grid = grid;
                    self.state.render_dirty = true;
                }
                let mut ortho = self.state.camera.orthographic;
                if ui.checkbox(&mut ortho, "Orthographic").changed() {
                    self.state.camera.set_orthographic(ortho);
                    self.state.render_dirty = true;
                }
                if ui.button("Focus (F)").clicked() {
                    self.state.focus_on_selected();
                }
                ui.separator();
                match self.state.active_tool {
                    ActiveTool::Select => {
                        ui.small("Select tool: click objects in the viewport or Explorer.");
                    }
                    ActiveTool::Move => {
                        ui.label("Move:");
                        for (label, delta) in [
                            ("X-", Vec3::new(-1.0, 0.0, 0.0)),
                            ("X+", Vec3::new(1.0, 0.0, 0.0)),
                            ("Y-", Vec3::new(0.0, -1.0, 0.0)),
                            ("Y+", Vec3::new(0.0, 1.0, 0.0)),
                            ("Z-", Vec3::new(0.0, 0.0, -1.0)),
                            ("Z+", Vec3::new(0.0, 0.0, 1.0)),
                        ] {
                            if ui.small_button(label).clicked() {
                                self.nudge_move(delta);
                            }
                        }
                    }
                    ActiveTool::Scale => {
                        ui.label("Scale (±25%):");
                        for (label, axis, factor) in [
                            ("X-", 0usize, 0.8f32),
                            ("X+", 0, 1.25),
                            ("Y-", 1, 0.8),
                            ("Y+", 1, 1.25),
                            ("Z-", 2, 0.8),
                            ("Z+", 2, 1.25),
                        ] {
                            if ui.small_button(label).clicked() {
                                self.nudge_scale(axis, factor);
                            }
                        }
                    }
                    ActiveTool::Rotate => {
                        ui.label("Rotate:");
                        for (label, axis, deg) in [
                            ("X-15°", 0usize, -15.0f32),
                            ("X+15°", 0, 15.0),
                            ("Y-15°", 1, -15.0),
                            ("Y+15°", 1, 15.0),
                            ("Z-15°", 2, -15.0),
                            ("Z+15°", 2, 15.0),
                        ] {
                            if ui.small_button(label).clicked() {
                                self.nudge_rotate(axis, deg);
                            }
                        }
                    }
                }
                ui.separator();
                let file = self
                    .state
                    .current_file
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Untitled".to_string());
                ui.label(format!("{}{}", file, if self.state.dirty { " *" } else { "" }));
                ui.separator();
                let (status, color) = match self.state.play_status {
                    PlayStatus::Stopped => ("Stopped", egui::Color32::from_rgb(160, 200, 160)),
                    PlayStatus::Playing => ("● Playing", egui::Color32::from_rgb(120, 230, 140)),
                    PlayStatus::Paused => ("⏸ Paused", egui::Color32::from_rgb(240, 200, 110)),
                };
                ui.colored_label(color, status);
                if self.state.play_status != PlayStatus::Stopped {
                    ui.small("(edits here are discarded on Stop)");
                }
            });
            ui.add_space(2.0);
        });
        if let Some(a) = action {
            self.do_action(a);
        }
    }

    fn show_explorer(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("explorer_panel")
            .resizable(true)
            .default_width(260.0)
            .width_range(190.0..=440.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.heading("Explorer");
                ui.horizontal(|ui| {
                    if ui.button("+ Part").clicked() {
                        let parent = self.insert_parent();
                        self.state.create_instance_cmd("Part", "Part", parent);
                    }
                    if ui.button("+ Folder").clicked() {
                        let parent = self.insert_parent();
                        self.state.create_instance_cmd("Folder", "Folder", parent);
                    }
                    if ui
                        .add_enabled(!self.state.selection.is_empty(), egui::Button::new("Delete"))
                        .clicked()
                    {
                        self.state.delete_selected_cmd();
                    }
                });
                ui.separator();
                let nodes = ExplorerModel::from_state(&self.state).nodes;
                let mut toggle: Option<u64> = None;
                let mut pick: Option<(u64, bool)> = None;
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        for node in &nodes {
                            ui.horizontal(|ui| {
                                ui.add_space(node.depth as f32 * 14.0);
                                if node.has_children {
                                    let arrow = if node.expanded { "▾" } else { "▸" };
                                    if ui
                                        .add(egui::Button::new(arrow).frame(false).small())
                                        .clicked()
                                    {
                                        toggle = Some(node.id);
                                    }
                                } else {
                                    ui.add_space(16.0);
                                }
                                let text = egui::RichText::new(format!("{}  ({})", node.name, node.class_name))
                                    .color(class_color(&node.class_name));
                                let resp = ui.selectable_label(node.selected, text);
                                if resp.clicked() {
                                    let additive = ui.input(|i| {
                                        i.modifiers.shift || i.modifiers.command || i.modifiers.ctrl
                                    });
                                    pick = Some((node.id, additive));
                                }
                            });
                        }
                    });
                if let Some(id) = toggle {
                    if !self.state.expanded_nodes.remove(&id) {
                        self.state.expanded_nodes.insert(id);
                    }
                }
                if let Some((id, additive)) = pick {
                    if additive {
                        self.state.toggle_selection(id);
                    } else {
                        self.state.select_single(id);
                    }
                }
            });
    }

    fn show_properties(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("properties_panel")
            .resizable(true)
            .default_width(310.0)
            .width_range(230.0..=500.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.heading("Properties");
                let model = PropertiesModel::from_state(&self.state);
                let Some(id) = model.instance else {
                    ui.separator();
                    ui.label("No instance selected.");
                    ui.label("Click an object in the viewport or Explorer.");
                    return;
                };
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Class:");
                    ui.monospace(&model.class_name);
                });
                ui.horizontal(|ui| {
                    ui.label("Path:");
                    ui.add(egui::Label::new(egui::RichText::new(&model.full_name).small()).truncate());
                });
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.name_edit).desired_width(170.0));
                    if resp.lost_focus() {
                        let trimmed = self.name_edit.trim().to_string();
                        if !trimmed.is_empty() && trimmed != model.name {
                            self.state.rename_cmd(id, &trimmed);
                            self.name_edit = trimmed;
                        } else {
                            self.name_edit = model.name.clone();
                        }
                    }
                });
                ui.separator();
                let mut pending_text: Option<(u64, String, PropertyKind, String)> = None;
                let mut pending_direct: Option<(String, Value)> = None;
                let scroll_height = (ui.available_height() - 86.0).max(80.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .max_height(scroll_height)
                    .show(ui, |ui| {
                        egui::Grid::new("properties_grid")
                            .num_columns(2)
                            .striped(true)
                            .spacing([8.0, 5.0])
                            .show(ui, |ui| {
                                for (field, value) in model.fields.iter().zip(model.values.iter()) {
                                    ui.label(&field.key);
                                    match field.kind {
                                        PropertyKind::Bool => {
                                            let mut b = matches!(value, Value::Bool(true));
                                            if ui.checkbox(&mut b, "").changed() {
                                                pending_direct =
                                                    Some((field.key.clone(), Value::Bool(b)));
                                            }
                                        }
                                        PropertyKind::Color3 => {
                                            let mut rgb = match value {
                                                Value::Color3(c) => *c,
                                                _ => [0.5, 0.5, 0.5],
                                            };
                                            if ui.color_edit_button_rgb(&mut rgb).changed() {
                                                pending_direct =
                                                    Some((field.key.clone(), Value::Color3(rgb)));
                                            }
                                        }
                                        kind if field.editable => {
                                            let buf = self
                                                .prop_edits
                                                .entry((id, field.key.clone()))
                                                .or_insert_with(|| format_property_value(value));
                                            let resp = ui.add(
                                                egui::TextEdit::singleline(buf).desired_width(160.0),
                                            );
                                            if resp.lost_focus() {
                                                pending_text = Some((
                                                    id,
                                                    field.key.clone(),
                                                    kind,
                                                    buf.clone(),
                                                ));
                                            }
                                        }
                                        _ => {
                                            ui.monospace(format_property_value(value));
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                if let Some((id, key, kind, text)) = pending_text {
                    let current = self
                        .state
                        .scene
                        .get_property(id, &key)
                        .map(format_property_value)
                        .unwrap_or_default();
                    if text != current {
                        match parse_property_value(kind, &text) {
                            Ok(v) => self.state.set_property_cmd(id, &key, v),
                            Err(e) => {
                                self.state
                                    .console_output
                                    .push(format!("[Property] {}: {}", key, e));
                                self.state.status_message = e;
                                self.prop_edits.insert((id, key), current);
                            }
                        }
                    }
                }
                if let Some((key, val)) = pending_direct {
                    self.state.set_property_cmd(id, &key, val);
                }
                ui.separator();
                ui.label("Add / set property:");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_prop_key)
                            .hint_text("Name")
                            .desired_width(95.0),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_prop_value)
                            .hint_text("e.g. 4, 1, 2")
                            .desired_width(125.0),
                    );
                    if ui.button("Set").clicked() {
                        let key = self.new_prop_key.trim().to_string();
                        if !key.is_empty() {
                            let value = parse_generic_value(&key, &self.new_prop_value);
                            self.state.set_property_cmd(id, &key, value);
                            self.new_prop_key.clear();
                            self.new_prop_value.clear();
                        }
                    }
                });
            });
    }

    fn show_bottom(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(true)
            .default_height(200.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(self.bottom_tab == BottomTab::Console, "Output / Console")
                        .clicked()
                    {
                        self.bottom_tab = BottomTab::Console;
                    }
                    if ui
                        .selectable_label(self.bottom_tab == BottomTab::Script, "Script Editor")
                        .clicked()
                    {
                        self.bottom_tab = BottomTab::Script;
                    }
                    ui.separator();
                    if ui.button("▶ Run Script").clicked() {
                        self.state.run_script();
                        self.bottom_tab = BottomTab::Console;
                    }
                    if ui.button("Clear Console").clicked() {
                        self.state.console_output.clear();
                    }
                });
                ui.separator();
                match self.bottom_tab {
                    BottomTab::Console => {
                        egui::ScrollArea::vertical()
                            .stick_to_bottom(true)
                            .auto_shrink([false; 2])
                            .show(ui, |ui| {
                                for line in &self.state.console_output {
                                    let color = if line.contains("Error") {
                                        egui::Color32::from_rgb(240, 120, 110)
                                    } else {
                                        egui::Color32::from_rgb(205, 212, 220)
                                    };
                                    ui.add(egui::Label::new(
                                        egui::RichText::new(line).monospace().size(12.0).color(color),
                                    ));
                                }
                            });
                    }
                    BottomTab::Script => {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.state.script_source)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(7),
                        );
                    }
                }
            });
    }

    fn show_viewport(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_size();
            let w = (avail.x.floor() as usize).max(16);
            let h = (avail.y.floor() as usize).max(16);
            self.state.set_viewport_size(w, h);
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(w as f32, h as f32),
                egui::Sense::click_and_drag(),
            );

            let mut dirty = false;
            if response.dragged_by(egui::PointerButton::Primary) {
                let d = response.drag_delta();
                let alt = ui.input(|i| i.modifiers.alt);
                if alt {
                    self.state.camera.pan(d.x, d.y);
                } else {
                    self.state.camera.orbit(d.x, d.y);
                }
                dirty = true;
            }
            if response.dragged_by(egui::PointerButton::Secondary)
                || response.dragged_by(egui::PointerButton::Middle)
            {
                let d = response.drag_delta();
                self.state.camera.pan(d.x, d.y);
                dirty = true;
            }
            if response.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.01 {
                    self.state.camera.zoom((-scroll * 0.0018).exp());
                    dirty = true;
                }
            }
            if dirty {
                self.state.render_dirty = true;
            }

            // Render + upload the software framebuffer as an egui texture.
            let need = self.state.render_dirty || self.texture.is_none() || self.tex_size != (w, h);
            if need {
                let fb = self.state.render_framebuffer();
                let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &fb.pixels);
                if self.texture.is_none() || self.tex_size != (w, h) {
                    self.texture = Some(ctx.load_texture("viewport", image, egui::TextureOptions::LINEAR));
                    self.tex_size = (w, h);
                } else if let Some(tex) = &self.texture {
                    tex.set(image, egui::TextureOptions::LINEAR);
                }
            }

            let painter = ui.painter_at(rect);
            if let Some(tex) = &self.texture {
                painter.image(
                    tex.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }

            // Click (no drag) picks an instance.
            if response.clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let lx = (pos.x - rect.min.x).clamp(0.0, w as f32 - 0.001);
                    let ly = (pos.y - rect.min.y).clamp(0.0, h as f32 - 0.001);
                    let additive = ui.input(|i| {
                        i.modifiers.shift || i.modifiers.command || i.modifiers.ctrl
                    });
                    match self.state.pick_viewport(lx, ly) {
                        Some(hit) => {
                            if additive {
                                self.state.toggle_selection(hit.instance_id);
                            } else {
                                self.state.select_single(hit.instance_id);
                            }
                        }
                        None => {
                            if !additive {
                                self.state.clear_selection();
                            }
                        }
                    }
                }
            }

            painter.text(
                rect.min + egui::vec2(10.0, 8.0),
                egui::Align2::LEFT_TOP,
                "LMB drag: orbit  |  LMB click: select  |  RMB/MMB drag: pan  |  Scroll: zoom  |  F: focus",
                egui::FontId::proportional(12.0),
                egui::Color32::from_rgba_unmultiplied(225, 230, 240, 175),
            );
            if self.state.play_status != PlayStatus::Stopped {
                let (label, color) = match self.state.play_status {
                    PlayStatus::Playing => ("▶ PLAYTEST RUNNING", egui::Color32::from_rgb(120, 235, 140)),
                    _ => ("⏸ PLAYTEST PAUSED", egui::Color32::from_rgb(245, 200, 100)),
                };
                painter.text(
                    rect.min + egui::vec2(10.0, 26.0),
                    egui::Align2::LEFT_TOP,
                    label,
                    egui::FontId::proportional(15.0),
                    color,
                );
            }
        });
    }

    fn show_file_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.clone() else { return };
        let mut path = dialog.path.clone();
        let err_text = self.dialog_error.clone();
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new(match dialog.kind {
            FileDialogKind::Open => "Open Place",
            FileDialogKind::SaveAs => "Save Place As",
        })
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label("File path:");
            let resp = ui.add(egui::TextEdit::singleline(&mut path).desired_width(420.0));
            ui.small("Use .rbxlx / .rbxl / .xml depending on rbx-formats support.");
            if let Some(err) = &err_text {
                ui.colored_label(egui::Color32::from_rgb(240, 110, 100), err);
            }
            ui.horizontal(|ui| {
                if ui.button("OK").clicked()
                    || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                {
                    confirm = true;
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });
        if let Some(d) = self.dialog.as_mut() {
            d.path = path.clone();
        }
        if cancel {
            self.dialog = None;
            self.dialog_error = None;
            return;
        }
        if confirm {
            let trimmed = path.trim().to_string();
            if trimmed.is_empty() {
                self.dialog_error = Some("Please enter a file path.".to_string());
                return;
            }
            let result = match dialog.kind {
                FileDialogKind::Open => {
                    self.state.open_place(std::path::Path::new(&trimmed))
                }
                FileDialogKind::SaveAs => {
                    self.state.save_place(std::path::Path::new(&trimmed))
                }
            };
            match result {
                Ok(()) => {
                    self.dialog = None;
                    self.dialog_error = None;
                }
                Err(e) => {
                    self.dialog_error = Some(e);
                }
            }
        }
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ctx);
        self.sync_fields();
        self.show_top(ctx);
        self.show_bottom(ctx);
        self.show_explorer(ctx);
        self.show_properties(ctx);
        self.show_viewport(ctx);
        self.show_file_dialog(ctx);
    }
}

/// Launch the native desktop editor window. Blocks until the window is closed.
pub fn run_gui() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("RustStudio Editor"),
        ..Default::default()
    };
    eframe::run_native(
        "RustStudio Editor",
        options,
        Box::new(|cc| Ok(Box::new(EditorApp::new(cc)))),
    )
}
