// RustStudio — Animation Integration
// Add to crates/rbx-script/src/lib.rs

pub mod animation;

// Add to crates/rbx-script/src/state.rs in EngineState:
use crate::animation::AnimationTracker;

pub struct EngineState {
    // ... existing fields
    pub animation_tracker: RefCell<AnimationTracker>,
}

impl EngineState {
    pub fn new() -> Self {
        Self {
            // ... existing
            animation_tracker: RefCell::new(AnimationTracker::new()),
        }
    }
}

// Add to playtest loop (crates/rbx-editor/src/gui.rs or rbx-cli):
// In frame update:
let dt = frame_time.as_secs_f32();
crate::animation::update_animations(&state, &lua, dt);
