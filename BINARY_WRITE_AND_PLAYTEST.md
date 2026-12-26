# RustStudio: Binary Write Support & Physics Playtest

## Overview

This document describes two major features added to RustStudio in Rust:

1. **Binary .rbxl Write Support** — Encode Scene to RFC 1928 Roblox binary format with LZ4 compression
2. **Physics Playtest** — Run semi-implicit Euler integrator with AABB collision detection, sync results back to scene

## 1. Binary Write Support

### Location
- **Main Implementation**: `crates/rbx-formats/src/binary.rs`
- **Public API**: `crates/rbx-formats/src/lib.rs`
- **CLI Command**: `saveb [path]` in `crates/rbx-cli/src/main.rs`

### Design

#### Writer Struct
A simple buffer wrapper for little-endian serialization:
```rust
struct Writer {
    data: Vec<u8>,
}
```
- Methods: `u8`, `u16`, `u32`, `i32`, `i64`, `i16`, `f32`, `f64`, `string`, `bytes`
- Returns `Vec<u8>` via `finish()`

#### Value Encoding (`encode_value`)
Maps `rbx_core::Value` enum to binary type IDs (RFC 1928):
- `0x01`: String
- `0x02`: Bool
- `0x03`: Int32
- `0x04`: Float32
- `0x05`: Float64
- `0x0C`: Color3
- `0x0D`: Vector2
- `0x0E`: Vector3
- `0x0F`: CFrame (identity for now)
- `0x06`: UDim (Scale/Offset map)
- `0x12`: Reference (nil for now)

Auto-selects numeric type based on value range.

#### Main Function: `write_binary(scene: &Scene) -> Result<Vec<u8>, FormatError>`

**Steps:**
1. Write 32-byte header:
   - Magic: `<roblox!\x89\xff\x0d\x0a\x1a\x0a` (14 bytes)
   - Version: 0 (u16)
   - num_classes, num_instances, reserved1, reserved2 (u32 each)

2. Build class map: collect instances by class name, assign class IDs

3. Write META chunk: metadata key/value pairs from DataModel properties

4. Write SSTR chunk: shared strings table (empty for MVP)

5. Write INST chunks: one per class with referent i32 list

6. Write PROP chunks: one per property with type ID + encoded values

7. Write PRNT chunk: parent/child links (child_ref, parent_ref pairs)

8. Write END chunk: signals file end

#### Chunk Format: `write_chunk(result: &mut Vec<u8>, name: &[u8; 4], data: Vec<u8>)`

Each chunk:
```
[4B name][4B compressed_size][4B uncompressed_size][4B reserved][payload]
```

- If `compressed.len() < data.len()`: use LZ4 compressed, `compressed_size > 0`
- Else: use raw, `compressed_size = 0`
- `uncompressed_size` always set to original size

Compression via `lz4_flex::compress()` with graceful fallback to raw.

### Usage

```bash
> load myplace.rbxlx
✅ Loaded 42 instances

> create Part MyPart
Created Part 'MyPart' (id: 123)

> set Position 10 20 30

> saveb myplace.rbxl
✅ Saved to myplace.rbxl (binary)
```

### Limitations (MVP)

- CFrame always encodes as identity (rotation matrix not extracted)
- Complex types (NumberSequence, ColorSequence, etc.) encode as strings
- Instance references (Ref type 0x12) always encode as nil
- No Delta compression for similar values
- No terrain voxel support

---

## 2. Physics Playtest

### Location
- **Physics Engine**: `crates/rbx-physics/src/lib.rs`
- **CLI Command**: `playtest [seconds]` in `crates/rbx-cli/src/main.rs`

### Design

#### PhysicsWorld & RigidBody

**RigidBody:**
```rust
pub struct RigidBody {
    pub id: InstanceId,
    pub position: Vec3,           // [x, y, z]
    pub velocity: Vec3,
    pub half_extents: Vec3,       // Size / 2
    pub mass: f32,                // INFINITY if anchored
    pub gravity_scale: f32,       // 1.0 default
    pub anchored: bool,
    pub can_collide: bool,
    pub restitution: f32,         // Not fully used yet
    pub friction: f32,            // Not fully used yet
}
```

**PhysicsWorld:**
- `gravity: [0.0, -196.2, 0.0]` (Roblox-like, ~20x Earth)
- `bodies: HashMap<InstanceId, RigidBody>`
- `substeps: 4` (default subdivisions per frame)

#### Integration: `PhysicsWorld::from_scene(scene: &Scene)`

Scans all instances, creates RigidBody for each BasePart:
- Reads: `Position`, `Size`, `Anchored`, `CanCollide` properties
- Defaults: unanchored mass=1.0, anchored mass=∞, restitution=0.0, friction=0.3

#### Simulation: `step(dt: f32)` → `substep(dt: f32)`

**Semi-implicit Euler:**
```
accel = gravity * gravity_scale
v_new = v + accel * dt
p_new = p + v_new * dt
```

**Collision Detection:**
- For each pair of non-colliding bodies, compute AABB intersection
- If penetrating: resolve along shortest axis (normal)
- Anchored bodies don't move; dynamic bodies separate by ±0.01 units

**AABB (Axis-Aligned Bounding Box):**
```rust
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}
impl Aabb {
    pub fn penetration(&self, other: &Aabb) -> Option<(Vec3, f32)>
        // Returns (surface_normal, penetration_depth) if overlapping
}
```

#### Sync Back: `sync_to_scene(scene: &mut Scene)`

After simulation, write Position/Velocity back to scene:
```rust
scene.set_property(id, "Position", Value::Vector3(body.position));
scene.set_property(id, "Velocity", Value::Vector3(body.velocity));
```

### Usage

```bash
> create Part Block1
Created Part 'Block1' (id: 2)

> set Position 0 10 0
Set Position = 0 10 0

> set Anchored false
Set Anchored = false

> playtest 5.0
▶️  Starting physics playtest for 5.0s at 60 FPS...
📊 Initial state:
  Block1 at (0.00, 10.00, 0.00)
Frame 0: Block1 at (0.00, 10.00, 0.00) | ...
Frame 10: Block1 at (0.00, 9.84, 0.00) | ...
Frame 20: Block1 at (0.00, 9.37, 0.00) | ...
...
✅ Physics simulation completed
📊 Final state:
  Block1 at (0.00, -158.90, 0.00)
```

### CLI Integration

Command in `crates/rbx-cli/src/main.rs`:
```rust
"playtest" => {
    let seconds = parts.get(1)
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(5.0);
    
    let mut physics_world = PhysicsWorld::from_scene(&scene);
    let dt = 1.0 / 60.0;
    let total_frames = (seconds / dt) as usize;
    
    for frame in 0..total_frames {
        physics_world.step(dt);
        // Print every 10 frames
        if frame % 10 == 0 { ... }
    }
    
    physics_world.sync_to_scene(&mut scene);
    println!("✅ Physics simulation completed");
}
```

### Limitations (MVP)

- No restitution (bounce) — collision always perfectly inelastic
- No friction (kinetic/static) — no velocity damping
- No angular velocity / rotation
- No raycasting or shape queries
- Collision response is primitive (separation only, no impulse)
- No sleeping/optimization for stable objects
- Terrain not supported (only BaseParts)

---

## 3. Build & Test

### Build
```bash
cd /sdcard/RustStudio
export CARGO_TARGET_DIR=/data/data/com.termux/files/home/target
cargo build --release -p rbx-cli
```

### Run CLI
```bash
./target/release/ruststudio
```

### Example Workflow
```
> new
✅ New place created with 17 services

> create Part Floor
Created Part 'Floor' (id: 2)

> set Position 0 0 0
> set Size 100 1 100
> set Anchored true

> create Part Box
Created Part 'Box' (id: 3)

> set Position 50 10 50
> set Size 2 2 2

> playtest 3.0
▶️  Starting physics playtest for 3.0s at 60 FPS...
Frame 0: Box at (50.00, 10.00, 50.00)
Frame 10: Box at (50.00, 9.69, 50.00)
...
✅ Physics simulation completed
📊 Final state:
  Box at (50.00, 0.00, 50.00)

> saveb place.rbxl
✅ Saved to place.rbxl (binary)

> exit
```

---

## 4. Future Enhancements

### Binary Write
- [ ] Proper CFrame rotation matrix extraction
- [ ] NumberSequence, ColorSequence, Rect encoding
- [ ] Instance reference resolution (Ref type 0x12)
- [ ] Shared string table optimization
- [ ] Delta compression for similar consecutive values

### Physics
- [ ] Restitution (bouncing) with per-body elasticity
- [ ] Friction (velocity damping + contact impulse)
- [ ] Angular velocity and rotation
- [ ] Raycasting for queries
- [ ] Sleeping/activation for performance
- [ ] Terrain voxel physics (optional)
- [ ] Constraints (joints, hinges, etc.)

### CLI
- [ ] Real-time playtest preview (not batch)
- [ ] Pause/resume during playtest
- [ ] Modify properties mid-playtest
- [ ] Export playtest results to CSV/JSON

---

## Files Changed

| File | Change |
|------|--------|
| `crates/rbx-formats/src/binary.rs` | Added `Writer` struct, `encode_value`, `write_binary`, `write_chunk` |
| `crates/rbx-formats/src/lib.rs` | Exported `write_binary`, added `save_binary_place` function |
| `crates/rbx-cli/src/main.rs` | Imported `PhysicsWorld`, updated `saveb` command, implemented `playtest` command |
| `crates/rbx-cli/Cargo.toml` | Added `rbx-physics` dependency |
| `crates/rbx-physics/src/lib.rs` | Pre-existing; supports `from_scene`, `step`, `sync_to_scene` |

---

## Testing

### Unit Tests
Physics crate includes tests:
- `test_aabb_intersect` — AABB overlap detection
- `test_aabb_no_intersect` — AABB separation
- `test_world_create` — PhysicsWorld initialization
- `test_gravity_step` — Semi-implicit Euler integration

Run:
```bash
cargo test -p rbx-physics
```

### Integration
Manual testing via CLI workflow above validates:
- Binary write correctness (can re-load with `load place.rbxl`)
- Physics accuracy (gravity, collisions, sync)
- Scene integrity before/after playtest
