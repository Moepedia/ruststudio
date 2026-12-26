use eframe::egui;
use rbx_core::{InstanceId, Scene, Value};
use rbx_editor::EditorState;
use rbx_formats::{load_place, save_place};
use std::path::PathBuf;

pub struct RustStudioApp {
    editor: EditorState,
    file_path: Option<PathBuf>,
    explorer_expanded: std::collections::HashSet<InstanceId>,
    script_editor_text: String,
    output_logs: Vec<String>,
}

impl Default for RustStudioApp {
    fn default() -> Self {
        Self {
            editor: EditorState::new(),
            file_path: None,
            explorer_expanded: Default::default(),
            script_editor_text: String::new(),
            output_logs: vec!["Ready.".to_string()],
        }
    }
}

impl eframe::App for RustStudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top menu bar
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New").clicked() {
                        self.editor = EditorState::new();
                        self.file_path = None;
                        self.output_logs.push("New place created".to_string());
                    }
                    if ui.button("Open...").clicked() {
                        // In real app, would use file dialog
                        self.output_logs.push("Open dialog (not implemented)".to_string());
                    }
                    if ui.button("Save").clicked() {
                        if let Some(path) = &self.file_path {
                            if let Err(e) = save_place(&self.editor.scene, path) {
                                self.output_logs.push(format!("Save failed: {e}"));
                            } else {
                                self.output_logs.push(format!("Saved to {}", path.display()));
                            }
                        } else {
                            self.output_logs.push("No file path set".to_string());
                        }
                    }
                    if ui.button("Exit").clicked() {
                        std::process::exit(0);
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo").clicked() {
                        self.editor.undo();
                    }
                    if ui.button("Redo").clicked() {
                        self.editor.redo();
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.label("View options placeholder");
                });
            });
        });

        // Left panel: Explorer (scene tree)
        egui::SidePanel::left("explorer").default_width(200.0).show(ctx, |ui| {
            ui.heading("Explorer");
            ui.separator();
            self.draw_explorer(ui);
        });

        // Right panel: Properties
        egui::SidePanel::right("properties").default_width(250.0).show(ctx, |ui| {
            ui.heading("Properties");
            ui.separator();
            if let Some(id) = self.editor.selected() {
                if let Some(inst) = self.editor.scene.get(id) {
                    ui.label(format!("Class: {}", inst.class_name));
                    ui.label(format!("Name: {}", inst.name));
                    if ui.button("Delete").clicked() {
                        self.editor.scene.remove(id);
                        self.editor.deselect_all();
                    }
                } else {
                    ui.label("Instance not found");
                }
            } else {
                ui.label("(no selection)");
            }
        });

        // Bottom panel: Output log
        egui::TopBottomPanel::bottom("output").default_height(150.0).show(ctx, |ui| {
            ui.heading("Output");
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                for log in &self.output_logs {
                    ui.label(log);
                }
            });
        });

        // Central panel: Viewport + Script editor tabs
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Viewport & Script Editor");
            ui.separator();

            if ui.button("Play").clicked() {
                self.editor.start_playtest();
                self.output_logs.push("Playtest started".to_string());
            }
            ui.same_line();
            if ui.button("Stop").clicked() {
                self.editor.stop_playtest();
                self.output_logs.push("Playtest stopped".to_string());
            }

            ui.separator();

            ui.label("Scene info:");
            ui.label(format!(
                "Instances: {}, Services: {}",
                self.editor.scene.instances.len(),
                self.editor
                    .scene
                    .children_of(self.editor.scene.root)
                    .len()
            ));

            ui.separator();
            ui.label("Script Editor:");
            ui.text_edit_multiline(&mut self.script_editor_text);

            if ui.button("Run Script").clicked() {
                self.output_logs.push("Script execution (not implemented)".to_string());
            }
        });
    }
}

impl RustStudioApp {
    fn draw_explorer(&mut self, ui: &mut egui::Ui) {
        self.draw_explorer_node(ui, self.editor.scene.root);
    }

    fn draw_explorer_node(&mut self, ui: &mut egui::Ui, id: InstanceId) {
        let inst = match self.editor.scene.get(id) {
            Some(i) => i,
            None => return,
        };

        let children = inst.children.clone();
        let has_children = !children.is_empty();
        let is_expanded = self.explorer_expanded.contains(&id);

        let mut new_expanded = is_expanded;
        if has_children {
            if ui.toggle_value(&mut new_expanded, format!("▼ {}", inst.name)).changed() {
                if new_expanded {
                    self.explorer_expanded.insert(id);
                } else {
                    self.explorer_expanded.remove(&id);
                }
            }
        } else {
            if ui.selectable_label(self.editor.selected() == Some(id), format!("  {}", inst.name)).clicked() {
                self.editor.select(id);
            }
        }

        if new_expanded {
            for child_id in children {
                self.draw_explorer_node(ui, child_id);
            }
        }
    }
}

pub fn run_gui() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "RustStudio 0.1.0",
        options,
        Box::new(|_cc| Ok(Box::new(RustStudioApp::default()))),
    )
}
