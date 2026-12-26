//! RustStudio editor UI and state management.
//!
//! Headless editor logic (no GUI framework dependency).

use rbx_core::{InstanceId, Scene, Value};
use std::collections::VecDeque;

#[derive(Clone)]
pub enum EditorCommand {
    SetProperty(InstanceId, String, Value),
    CreateInstance(String, String, Option<InstanceId>),
    DeleteInstance(InstanceId),
    SetParent(InstanceId, Option<InstanceId>),
    SetName(InstanceId, String),
}

pub struct EditorState {
    pub scene: Scene,
    pub selection: Vec<InstanceId>,
    pub undo_stack: VecDeque<EditorCommand>,
    pub redo_stack: VecDeque<EditorCommand>,
    pub dirty: bool,
    pub playtest_active: bool,
}

impl EditorState {
    pub fn new() -> Self {
        EditorState {
            scene: Scene::with_services(),
            selection: Vec::new(),
            undo_stack: VecDeque::new(),
            redo_stack: VecDeque::new(),
            dirty: false,
            playtest_active: false,
        }
    }

    pub fn from_scene(scene: Scene) -> Self {
        EditorState {
            scene,
            selection: Vec::new(),
            undo_stack: VecDeque::new(),
            redo_stack: VecDeque::new(),
            dirty: false,
            playtest_active: false,
        }
    }

    pub fn select(&mut self, id: InstanceId) {
        self.selection = vec![id];
    }

    pub fn deselect_all(&mut self) {
        self.selection.clear();
    }

    pub fn selected(&self) -> Option<InstanceId> {
        self.selection.first().copied()
    }

    pub fn execute_command(&mut self, cmd: EditorCommand) {
        match &cmd {
            EditorCommand::SetProperty(id, key, val) => {
                self.scene.set_property(*id, key, val.clone());
            }
            EditorCommand::CreateInstance(class_name, name, parent) => {
                self.scene.create(class_name, name, *parent);
            }
            EditorCommand::DeleteInstance(id) => {
                self.scene.remove(*id);
            }
            EditorCommand::SetParent(id, parent) => {
                self.scene.set_parent(*id, *parent);
            }
            EditorCommand::SetName(id, name) => {
                if let Some(inst) = self.scene.get_mut(*id) {
                    inst.name = name.clone();
                }
            }
        }
        self.undo_stack.push_back(cmd);
        self.redo_stack.clear();
        self.dirty = true;
    }

    pub fn undo(&mut self) {
        if let Some(cmd) = self.undo_stack.pop_back() {
            // Reverse command (simplified)
            self.redo_stack.push_back(cmd);
            self.dirty = true;
        }
    }

    pub fn redo(&mut self) {
        if let Some(cmd) = self.redo_stack.pop_back() {
            self.execute_command(cmd);
        }
    }

    pub fn start_playtest(&mut self) {
        self.playtest_active = true;
    }

    pub fn stop_playtest(&mut self) {
        self.playtest_active = false;
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_creation() {
        let editor = EditorState::new();
        assert_eq!(editor.selection.len(), 0);
        assert!(!editor.playtest_active);
    }

    #[test]
    fn test_selection() {
        let mut editor = EditorState::new();
        editor.select(1);
        assert_eq!(editor.selected(), Some(1));
    }

    #[test]
    fn test_command_execution() {
        let mut editor = EditorState::new();
        let ws = editor.scene.get_service("Workspace").unwrap();
        let cmd = EditorCommand::CreateInstance("Part".to_string(), "TestPart".to_string(), Some(ws));
        editor.execute_command(cmd);
        assert!(editor.dirty);
    }
}
