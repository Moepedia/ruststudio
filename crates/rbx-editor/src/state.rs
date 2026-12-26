//! Editor tools, undo/redo stack, command model, explorer and property models.

use rbx_core::{InstanceId, Scene, Value};
use rbx_physics::PhysicsWorld;
use rbx_render::{pick_instance, Camera, FrameBuffer, PickHit, RenderOptions};
use rbx_script::LuauEngine;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveTool {
    Select,
    Move,
    Scale,
    Rotate,
}

impl Default for ActiveTool {
    fn default() -> Self {
        ActiveTool::Select
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayStatus {
    Stopped,
    Playing,
    Paused,
}

impl Default for PlayStatus {
    fn default() -> Self {
        PlayStatus::Stopped
    }
}

/// Primitive command unit for undo/redo history.
#[derive(Clone, Debug)]
pub enum Command {
    SetProperty {
        id: InstanceId,
        key: String,
        old_val: Option<Value>,
        new_val: Value,
    },
    CreateInstance {
        id: InstanceId,
        class_name: String,
        name: String,
        parent: Option<InstanceId>,
        properties: BTreeMap<String, Value>,
    },
    DeleteInstance {
        id: InstanceId,
        class_name: String,
        name: String,
        parent: Option<InstanceId>,
        properties: BTreeMap<String, Value>,
        children_snapshot: Vec<InstanceSnapshot>,
    },
    ReparentInstance {
        id: InstanceId,
        old_parent: Option<InstanceId>,
        new_parent: Option<InstanceId>,
    },
    RenameInstance {
        id: InstanceId,
        old_name: String,
        new_name: String,
    },
    Batch(Vec<Command>),
}

#[derive(Clone, Debug)]
pub struct InstanceSnapshot {
    pub id: InstanceId,
    pub class_name: String,
    pub name: String,
    pub parent: Option<InstanceId>,
    pub properties: BTreeMap<String, Value>,
    pub children: Vec<InstanceSnapshot>,
}

impl InstanceSnapshot {
    pub fn capture(scene: &Scene, id: InstanceId) -> Option<Self> {
        let inst = scene.get(id)?;
        let children = inst
            .children
            .iter()
            .filter_map(|c| Self::capture(scene, *c))
            .collect();
        Some(InstanceSnapshot {
            id: inst.id,
            class_name: inst.class_name.clone(),
            name: inst.name.clone(),
            parent: inst.parent,
            properties: inst.properties.clone(),
            children,
        })
    }

    pub fn restore(&self, scene: &mut Scene) {
        if scene.get(self.id).is_none() {
            let restored = scene.create(&self.class_name, &self.name, self.parent);
            replace_instance_id(scene, restored, self.id);
        }
        if let Some(inst) = scene.get_mut(self.id) {
            inst.class_name = self.class_name.clone();
            inst.name = self.name.clone();
            inst.parent = self.parent;
            inst.properties = self.properties.clone();
        }
        for child in &self.children {
            child.restore(scene);
        }
    }
}

/// Move an instance created under a freshly allocated id to its historical id,
/// fixing parent/child links so undo/redo keeps references stable.
fn replace_instance_id(scene: &mut Scene, old: InstanceId, new: InstanceId) {
    if old == new {
        return;
    }
    let Some(mut inst) = scene.instances.remove(&old) else { return };
    inst.id = new;
    let parent = inst.parent;
    let children = inst.children.clone();
    scene.instances.insert(new, inst);
    if let Some(p) = parent.and_then(|p| scene.instances.get_mut(&p)) {
        for c in p.children.iter_mut() {
            if *c == old {
                *c = new;
            }
        }
    }
    for c in children {
        if let Some(ci) = scene.instances.get_mut(&c) {
            ci.parent = Some(new);
        }
    }
}

/// High-level editor state encapsulating the active scene, camera, selection,
/// command history, playtest state, script console output and rendering cache.
pub struct EditorState {
    pub scene: Scene,
    pub selection: HashSet<InstanceId>,
    pub primary_selection: Option<InstanceId>,
    pub expanded_nodes: HashSet<InstanceId>,
    pub active_tool: ActiveTool,
    pub camera: Camera,
    pub render_options: RenderOptions,
    pub undo_stack: Vec<Command>,
    pub redo_stack: Vec<Command>,
    pub dirty: bool,
    pub current_file: Option<PathBuf>,
    pub play_status: PlayStatus,
    pub play_snapshot: Option<Scene>,
    pub script_source: String,
    pub console_output: Vec<String>,
    pub status_message: String,
    pub viewport_width: usize,
    pub viewport_height: usize,
    pub cached_framebuffer: Option<FrameBuffer>,
    pub render_dirty: bool,
    pub physics_world: Option<PhysicsWorld>,
    pub script_engine: Option<(LuauEngine, Rc<RefCell<Scene>>)>,
    pub playtest_time: f32,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorState {
    pub fn new() -> Self {
        let scene = Scene::with_services();
        let mut expanded_nodes = HashSet::new();
        expanded_nodes.insert(scene.root);
        if let Some(ws) = scene.get_service("Workspace") {
            expanded_nodes.insert(ws);
        }
        let mut state = EditorState {
            scene,
            selection: HashSet::new(),
            primary_selection: None,
            expanded_nodes,
            active_tool: ActiveTool::Select,
            camera: Camera::default(),
            render_options: RenderOptions::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            dirty: false,
            current_file: None,
            play_status: PlayStatus::Stopped,
            play_snapshot: None,
            script_source: "-- Enter Lua script to run on scene\nprint(\"Hello Studio!\")\n"
                .to_string(),
            console_output: vec!["[Editor] Ready.".to_string()],
            status_message: "Ready".to_string(),
            viewport_width: 800,
            viewport_height: 600,
            cached_framebuffer: None,
            render_dirty: true,
        };
        state.rebuild_render_options();
        state
    }

    pub fn set_viewport_size(&mut self, width: usize, height: usize) {
        let w = width.max(16);
        let h = height.max(16);
        if self.viewport_width != w || self.viewport_height != h {
            self.viewport_width = w;
            self.viewport_height = h;
            self.render_dirty = true;
        }
    }

    pub fn rebuild_render_options(&mut self) {
        self.render_options.selected = self.selection.clone();
    }

    pub fn render_framebuffer(&mut self) -> &FrameBuffer {
        if self.render_dirty || self.cached_framebuffer.is_none() {
            self.rebuild_render_options();
            let fb = rbx_render::render_scene(
                &self.scene,
                &self.camera,
                self.viewport_width,
                self.viewport_height,
                &self.render_options,
            );
            self.cached_framebuffer = Some(fb);
            self.render_dirty = false;
        }
        self.cached_framebuffer.as_ref().unwrap()
    }

    // --- Selection ---

    pub fn select_single(&mut self, id: InstanceId) {
        self.selection.clear();
        self.selection.insert(id);
        self.primary_selection = Some(id);
        self.render_dirty = true;
    }

    pub fn toggle_selection(&mut self, id: InstanceId) {
        if self.selection.contains(&id) {
            self.selection.remove(&id);
            if self.primary_selection == Some(id) {
                self.primary_selection = self.selection.iter().copied().next();
            }
        } else {
            self.selection.insert(id);
            self.primary_selection = Some(id);
        }
        self.render_dirty = true;
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
        self.primary_selection = None;
        self.render_dirty = true;
    }

    // --- Commands / Undo / Redo ---

    pub fn execute_command(&mut self, cmd: Command) {
        self.apply_command_internal(&cmd, false);
        self.undo_stack.push(cmd);
        self.redo_stack.clear();
        self.dirty = true;
        self.render_dirty = true;
    }

    fn apply_command_internal(&mut self, cmd: &Command, reverse: bool) {
        match cmd {
            Command::SetProperty { id, key, old_val, new_val } => {
                let target: Option<&Value> = if reverse { old_val.as_ref() } else { Some(new_val) };
                if let Some(val) = target {
                    self.scene.set_property(*id, key, val.clone());
                } else if let Some(inst) = self.scene.get_mut(*id) {
                    inst.properties.remove(key);
                }
            }
            Command::CreateInstance { id, class_name, name, parent, properties } => {
                if reverse {
                    self.scene.remove(*id);
                    self.selection.remove(id);
                } else {
                    let created = self.scene.create(class_name, name, *parent);
                    replace_instance_id(&mut self.scene, created, *id);
                    for (k, v) in properties {
                        self.scene.set_property(*id, k, v.clone());
                    }
                }
            }
            Command::DeleteInstance { id, class_name, name, parent, properties, children_snapshot } => {
                if reverse {
                    let restored = self.scene.create(class_name, name, *parent);
                    replace_instance_id(&mut self.scene, restored, *id);
                    for (k, v) in properties {
                        self.scene.set_property(*id, k, v.clone());
                    }
                    for child in children_snapshot {
                        child.restore(&mut self.scene);
                    }
                } else {
                    self.scene.remove(*id);
                    self.selection.remove(id);
                }
            }
            Command::ReparentInstance { id, old_parent, new_parent } => {
                let p = if reverse { *old_parent } else { *new_parent };
                self.scene.set_parent(*id, p);
            }
            Command::RenameInstance { id, old_name, new_name } => {
                let n = if reverse { old_name } else { new_name };
                if self.scene.get(*id).is_some() {
                    // Keep Instance::name and the mirrored "Name" property in sync.
                    self.scene.set_property(*id, "Name", Value::String(n.clone()));
                }
                if let Some(inst) = self.scene.get_mut(*id) {
                    inst.name = n.clone();
                    if let Some(Value::String(name_prop)) = inst.properties.get_mut("Name") {
                        *name_prop = n.clone();
                    }
                }
                self.scene.version = self.scene.version.wrapping_add(1);
            }
            Command::Batch(cmds) => {
                if reverse {
                    for c in cmds.iter().rev() {
                        self.apply_command_internal(c, true);
                    }
                } else {
                    for c in cmds {
                        self.apply_command_internal(c, false);
                    }
                }
            }
        }
    }

    pub fn undo(&mut self) -> bool {
        if let Some(cmd) = self.undo_stack.pop() {
            self.apply_command_internal(&cmd, true);
            self.redo_stack.push(cmd);
            self.dirty = true;
            self.render_dirty = true;
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(cmd) = self.redo_stack.pop() {
            self.apply_command_internal(&cmd, false);
            self.undo_stack.push(cmd);
            self.dirty = true;
            self.render_dirty = true;
            true
        } else {
            false
        }
    }

    // --- High-level actions ---

    pub fn set_property_cmd(&mut self, id: InstanceId, key: &str, new_val: Value) {
        let old_val = self.scene.get_property(id, key).cloned();
        let mut cmds = vec![Command::SetProperty {
            id,
            key: key.to_string(),
            old_val,
            new_val: new_val.clone(),
        }];
        // Keep the canonical "Color" and the legacy/alias "Color3" properties in sync
        // when both exist on the instance (the renderer accepts either).
        if matches!(new_val, Value::Color3(_)) {
            if let Some(mirror_key) = match key {
                "Color" => Some("Color3"),
                "Color3" => Some("Color"),
                _ => None,
            } {
                if let Some(mirror_old) = self.scene.get_property(id, mirror_key).cloned() {
                    cmds.push(Command::SetProperty {
                        id,
                        key: mirror_key.to_string(),
                        old_val: Some(mirror_old),
                        new_val,
                    });
                }
            }
        }
        if cmds.len() == 1 {
            self.execute_command(cmds.pop().unwrap());
        } else {
            self.execute_command(Command::Batch(cmds));
        }
    }

    pub fn rename_cmd(&mut self, id: InstanceId, new_name: &str) {
        if let Some(inst) = self.scene.get(id) {
            let old_name = inst.name.clone();
            if old_name != new_name {
                self.execute_command(Command::RenameInstance {
                    id,
                    old_name,
                    new_name: new_name.to_string(),
                });
            }
        }
    }

    pub fn create_instance_cmd(
        &mut self,
        class_name: &str,
        name: &str,
        parent: Option<InstanceId>,
    ) -> InstanceId {
        let parent = parent.or_else(|| self.scene.get_service("Workspace")).or(Some(self.scene.root));
        let next = self.scene.next_id.max(1);
        let cmd = Command::CreateInstance {
            id: next,
            class_name: class_name.to_string(),
            name: name.to_string(),
            parent,
            properties: BTreeMap::new(),
        };
        self.execute_command(cmd);
        self.select_single(next);
        next
    }

    pub fn delete_selected_cmd(&mut self) {
        let to_del: Vec<InstanceId> = self.selection.iter().copied().collect();
        if to_del.is_empty() {
            return;
        }
        let mut cmds = vec![];
        for id in to_del {
            if id == self.scene.root {
                continue;
            }
            if let Some(inst) = self.scene.get(id) {
                let children_snapshot = inst
                    .children
                    .iter()
                    .filter_map(|c| InstanceSnapshot::capture(&self.scene, *c))
                    .collect();
                cmds.push(Command::DeleteInstance {
                    id,
                    class_name: inst.class_name.clone(),
                    name: inst.name.clone(),
                    parent: inst.parent,
                    properties: inst.properties.clone(),
                    children_snapshot,
                });
            }
        }
        if !cmds.is_empty() {
            self.execute_command(Command::Batch(cmds));
            self.clear_selection();
        }
    }

    pub fn reparent_cmd(&mut self, id: InstanceId, new_parent: Option<InstanceId>) {
        if let Some(inst) = self.scene.get(id) {
            let old_parent = inst.parent;
            if old_parent != new_parent {
                self.execute_command(Command::ReparentInstance { id, old_parent, new_parent });
            }
        }
    }

    // --- File operations ---

    pub fn new_place(&mut self) {
        *self = EditorState::new();
        self.status_message = "New place created".to_string();
    }

    pub fn open_place(&mut self, path: &Path) -> Result<(), String> {
        let scene = rbx_formats::load_place(path).map_err(|e| e.to_string())?;
        self.scene = scene;
        self.selection.clear();
        self.primary_selection = None;
        self.expanded_nodes.clear();
        self.expanded_nodes.insert(self.scene.root);
        if let Some(ws) = self.scene.get_service("Workspace") {
            self.expanded_nodes.insert(ws);
        }
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.dirty = false;
        self.current_file = Some(path.to_path_buf());
        self.status_message = format!("Opened {}", path.display());
        self.render_dirty = true;
        Ok(())
    }

    pub fn save_place(&mut self, path: &Path) -> Result<(), String> {
        rbx_formats::save_place(&self.scene, path).map_err(|e| e.to_string())?;
        self.dirty = false;
        self.current_file = Some(path.to_path_buf());
        self.status_message = format!("Saved {}", path.display());
        Ok(())
    }

    // --- Playtest ---

    pub fn playtest_start(&mut self) {
        if self.play_status == PlayStatus::Stopped {
            self.play_snapshot = Some(self.scene.clone());
            self.play_status = PlayStatus::Playing;
            self.console_output.push("[Playtest] Started.".to_string());
            self.status_message = "Playtesting...".to_string();
        } else if self.play_status == PlayStatus::Paused {
            self.play_status = PlayStatus::Playing;
            self.console_output.push("[Playtest] Resumed.".to_string());
        }
    }

    pub fn playtest_pause(&mut self) {
        if self.play_status == PlayStatus::Playing {
            self.play_status = PlayStatus::Paused;
            self.console_output.push("[Playtest] Paused.".to_string());
            self.status_message = "Playtest Paused".to_string();
        }
    }

    pub fn playtest_stop(&mut self) {
        if self.play_status != PlayStatus::Stopped {
            if let Some(snapshot) = self.play_snapshot.take() {
                self.scene = snapshot;
            }
            self.play_status = PlayStatus::Stopped;
            self.console_output.push("[Playtest] Stopped; scene restored.".to_string());
            self.status_message = "Playtest Stopped".to_string();
            self.render_dirty = true;
        }
    }

    pub fn run_script(&mut self) {
        let src = self.script_source.clone();
        let (engine, scene_rc) = match rbx_script::ScriptEngine::from_scene(self.scene.clone()) {
            Ok(pair) => pair,
            Err(e) => {
                self.console_output.push(format!("[Script Error] {}", e));
                self.status_message = "Script Error".to_string();
                return;
            }
        };
        let result = engine.execute(&src);
        for line in engine.logs() {
            self.console_output.push(line);
        }
        match result {
            Ok(value) => {
                // Scripts can mutate the scene through the shared handle.
                self.scene = scene_rc.borrow().clone();
                if !matches!(value, rbx_script::ScriptValue::Nil) {
                    self.console_output.push(format!("[Script] Result: {:?}", value));
                }
                self.console_output.push("[Script] Executed successfully.".to_string());
                self.status_message = "Script Executed".to_string();
                self.render_dirty = true;
            }
            Err(e) => {
                self.console_output.push(format!("[Script Error] {}", e));
                self.status_message = "Script Error".to_string();
            }
        }
    }

    // --- Viewport mouse pick ---

    pub fn pick_viewport(&self, px: f32, py: f32) -> Option<PickHit> {
        let ray = rbx_render::ray_from_viewport(
            &self.camera,
            px,
            py,
            self.viewport_width as f32,
            self.viewport_height as f32,
        );
        pick_instance(&self.scene, &ray)
    }

    pub fn focus_on_selected(&mut self) {
        if let Some(id) = self.primary_selection {
            if let Some(center) = rbx_render::scene::part_center(&self.scene, id) {
                self.camera.focus(center, None);
                self.render_dirty = true;
            }
        }
    }
}
