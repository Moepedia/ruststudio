# RustStudio → 100% Roblox Studio Parity Roadmap

**Current**: ~30-40% overall (~70% core editor)  
**Target**: 100% (realistically 90-95%, cloud features impossible without Roblox backend)  
**Timeline**: 4-8 weeks aggressive (1 dev) | 2-3 weeks (team 3-4)

---

## ✅ P0: BLOCKERS (Must Fix First) — 2 weeks

### 1. Binary Format Conformance ⭐⭐⭐
**Current**: Custom format, tidak kompatibel Studio  
**Target**: Wire-compatible `.rbxl`/`.rbxm` read/write

**Tasks**:
- [ ] Reverse-engineer format v1 (modern interleaved, varint, zstd/lz4)
- [ ] Property type encoding: CFrame rotation, Vector3, arrays, refs, SharedString
- [ ] Chunk: META, SSTR, INST, PROP, PRNT, END, SIGN (signature optional)
- [ ] Test: save RustStudio → open Studio → verify lossless
- [ ] Test: open Studio place → edit RustStudio → save → reopen Studio
- [ ] Conformance suite: 50+ test files from Studio (baseplate, complex game, terrain, GUI)

**Files**: `crates/rbx-formats/src/binary.rs`  
**LOC**: ~800 rewrite  
**Time**: 4-5 days

---

### 2. Terrain Format Roblox-Compatible ⭐⭐⭐
**Current**: Custom `RBXT` format, tidak bisa dibuka Studio  
**Target**: Smooth terrain v3 (Region3int16, 4x4x4 voxels, occupancy, materials)

**Tasks**:
- [ ] Research: extract terrain from Studio `.rbxl`, reverse format
- [ ] Implement: Terrain instance `SmoothGrid` property (compressed voxel data)
- [ ] Encoding: RLE + deflate/lz4, Region3int16 chunks
- [ ] Integration: `rbx-physics` collision, `rbx-render` mesh generation
- [ ] CLI: `terrain` commands use real format
- [ ] Test: create terrain → save → open Studio → edit → verify

**Files**: `crates/rbx-terrain/src/serialize.rs`, `src/terrain.rs`  
**LOC**: ~400 rewrite  
**Time**: 3 days

---

### 3. Wire All Crates Together ⭐⭐
**Current**: `rbx-editor` GUI tidak pakai physics/terrain/net/plugins  
**Target**: Integrated editor — Play runs physics, viewport shows terrain, plugins load

**Tasks**:
- [ ] `rbx-editor` Cargo.toml: add deps `rbx-physics`, `rbx-terrain`, `rbx-net`, `rbx-plugins`, `rbx-reflect`
- [ ] GUI toolbar Play: jalankan physics loop + script execution
- [ ] GUI viewport: render terrain mesh, physics debug draw (AABB/OBB)
- [ ] GUI Explorer: use `rbx-reflect` untuk icons, class metadata, insert menu
- [ ] GUI Properties: schema-driven editors (Vector3 widget, Color picker, enum dropdown, Ref picker)
- [ ] Plugin system: load di startup, toolbar/dock GUI integration
- [ ] Network: `server`/`connect` modes di GUI (menu Server → Host/Join)

**Files**: `crates/rbx-editor/src/gui.rs`, `src/state.rs`, `Cargo.toml`  
**LOC**: ~600 additions  
**Time**: 3 days

---

### 4. Luau API Services Complete ⭐⭐
**Current**: Basic Instance, task stub, beberapa datatype  
**Target**: 20+ services behavior penuh

**Services to implement**:
- [ ] `RunService`: Heartbeat, Stepped, RenderStepped events (frame scheduler)
- [ ] `Players`: LocalPlayer, GetPlayers(), PlayerAdded event, Character spawn
- [ ] `UserInputService`: InputBegan, InputEnded, mouse/keyboard/touch
- [ ] `TweenService`: Create(), TweenInfo, play/pause/cancel
- [ ] `ContextActionService`: BindAction, priority, mobile buttons
- [ ] `CollectionService`: GetTagged, AddTag, RemoveTag, GetInstanceAddedSignal
- [ ] `HttpService`: JSONEncode/Decode, GetAsync, PostAsync (sandbox: local only)
- [ ] `DataStoreService`: GetDataStore, GetAsync, SetAsync (local file-based stub)
- [ ] `SoundService`: play audio (integrate rodio or kira)
- [ ] `Lighting`: time of day, ambient, brightness behavior
- [ ] `Workspace`: CurrentCamera, Terrain, PrimaryPart, Raycast()

**Events to wire**:
- [ ] Instance: ChildAdded, ChildRemoved, DescendantAdded, DescendantRemoving, AncestryChanged
- [ ] BasePart: Touched, TouchEnded (physics collision callback)
- [ ] Humanoid: Died, HealthChanged, Jumping, Running, StateChanged
- [ ] Player: CharacterAdded, CharacterRemoving
- [ ] ClickDetector, ProximityPrompt

**Files**: `crates/rbx-script/src/services/`, `src/instance.rs`  
**LOC**: ~1,200  
**Time**: 4 days

---

### 5. Physics Production-Grade ⭐⭐
**Current**: AABB only, no rotation  
**Target**: OBB, constraints, Humanoid, terrain collision

**Tasks**:
- [ ] OBB collision (rotation via quaternion/Euler)
- [ ] Constraints: Weld, Motor6D, Hinge, BallSocket, Spring, Prismatic, Rope
- [ ] Raycast API: `Workspace:Raycast(origin, direction, params)`
- [ ] Humanoid controller: walk/jump, FloorMaterial, grounded, slope limit
- [ ] Terrain collision: voxel AABB tree, heightmap raycast
- [ ] Collision groups: SetPartCollisionGroup, GetCollisionGroupId, filters
- [ ] Network ownership: SetNetworkOwner, automatic physics replication

**Files**: `crates/rbx-physics/src/lib.rs`, `src/collision.rs`, `src/humanoid.rs`, `src/raycast.rs`  
**LOC**: ~1,000  
**Time**: 5 days

**Total P0**: ~12-14 days (2 weeks aggressive)

---

## ✅ P1: FEATURE PARITY (Critical Missing) — 3 weeks

### 6. Renderer GPU (wgpu) ⭐⭐⭐
**Current**: Software rasterizer, slow  
**Target**: Hardware-accelerated 3D, 60 FPS dengan 1000+ parts

**Tasks**:
- [ ] Replace software raster dengan wgpu
- [ ] Shader pipeline: PBR vertex/fragment (WGSL)
- [ ] Mesh support: Part (cube), Sphere, Cylinder, Wedge, MeshPart (OBJ/glTF)
- [ ] Material system: Plastic, Metal, Wood, Grass, texture maps (albedo, normal, roughness, metallic)
- [ ] Lighting: directional (sun), point lights, ambient, shadow mapping
- [ ] Skybox: gradient default, cubemap support
- [ ] GUI rendering: ScreenGui, SurfaceGui, BillboardGui (texture → quads)
- [ ] Terrain mesh: generate from voxel chunks, LOD
- [ ] Camera: perspective, orthographic, orbit, fly (WASD)
- [ ] Picking: ray-mesh intersection for click-to-select

**Files**: `crates/rbx-render/src/` (full rewrite ~2,500 LOC)  
**Time**: 7 days

---

### 7. Script Lifecycle & Scheduler ⭐⭐
**Current**: Scripts tidak auto-run, task.wait sinkron  
**Target**: Frame-driven scheduler, coroutine, Script/LocalScript auto-execute

**Tasks**:
- [ ] Scheduler: RunService Heartbeat (60 FPS), queue tasks, yield/resume coroutines
- [ ] Script execution: auto-run `Script` di server, `LocalScript` di client (playtest)
- [ ] `require()`: load ModuleScript, cache, circular dep detection
- [ ] Context: `script`, `script.Parent`, `script:GetFullName()`
- [ ] Debugger hooks: breakpoint, call stack, watch (mlua limitations)
- [ ] Error handling: pcall/xpcall, stack trace with line numbers

**Files**: `crates/rbx-script/src/scheduler.rs`, `src/lib.rs`  
**LOC**: ~700  
**Time**: 4 days

---

### 8. Plugin System Production ⭐
**Current**: Basic sandbox, no GUI integration  
**Target**: Full Studio plugin API, dock widgets visible

**Tasks**:
- [ ] PluginToolbar/Button UI di editor toolbar (egui integration)
- [ ] DockWidgetPluginGui: render Lua ImGui → egui panels
- [ ] PluginMouse: ray from viewport, hit testing
- [ ] ChangeHistoryService: undo/redo stack terhubung editor
- [ ] Selection service: multi-select, selection changed signal
- [ ] Studio service: Theme, settings
- [ ] Plugin permissions: HttpService, DataStoreService enable flags
- [ ] Built-in plugins: Explorer.lua, Properties.lua, Terrain.lua

**Files**: `crates/rbx-plugins/src/api.rs`, `crates/rbx-editor/src/plugins.rs`  
**LOC**: ~800  
**Time**: 4 days

---

### 9. GUI Instances Rendering ⭐⭐
**Current**: Tidak ada GUI rendering  
**Target**: ScreenGui, TextLabel, ImageLabel, Frame, Button

**Tasks**:
- [ ] GUI tree: render order, ZIndex, clipping
- [ ] Widgets: Frame, TextLabel, TextButton, ImageLabel, ImageButton, ScrollingFrame
- [ ] Layout: UIListLayout, UIGridLayout, UIPadding, UIScale, UIAspectRatio
- [ ] Input: MouseButton1Click, MouseEnter, InputBegan
- [ ] Text rendering: font (egui default), TextScaled, TextWrapped
- [ ] Images: load from Content ID (rbxasset stub), ImageRectOffset/Size

**Files**: `crates/rbx-render/src/gui.rs`  
**LOC**: ~900  
**Time**: 5 days

---

### 10. Datatypes Complete ⭐
**Current**: Vector3, CFrame, Color3, UDim2  
**Target**: Semua 30+ Roblox datatypes

**Missing**:
- [ ] Ray, Region3, Region3int16
- [ ] NumberSequence, ColorSequence, NumberRange
- [ ] PhysicalProperties, Faces, Axes
- [ ] Font, TweenInfo, PathWaypoint
- [ ] DateTime, Random
- [ ] Enum userdata (Material.Plastic, PartType.Ball, dll)

**Files**: `crates/rbx-script/src/datatypes.rs`  
**LOC**: ~600  
**Time**: 2 days

**Total P1**: ~22 days (3 weeks)

---

## ✅ P2: POLISH & ECOSYSTEM (Nice to Have) — 2+ weeks

### 11. Animation System
- [ ] KeyframeSequence, Keyframe, Pose
- [ ] AnimationTrack: Play, Stop, AdjustSpeed, TimePosition
- [ ] Animator: LoadAnimation, motor6d interpolation
- [ ] Animation editor UI

**Time**: 5 days

---

### 12. Audio System
- [ ] Sound, SoundGroup
- [ ] Play, Pause, Stop, Volume, Pitch, Looped
- [ ] 3D positional audio (doppler, attenuation)
- [ ] Integration: rodio or kira crate

**Time**: 3 days

---

### 13. Particles & Effects
- [ ] ParticleEmitter, Beam, Trail
- [ ] Fire, Smoke, Sparkles (legacy)
- [ ] Render: billboard quads, texture atlas

**Time**: 4 days

---

### 14. Asset Pipeline
- [ ] Import: FBX, glTF/GLB, OBJ, Draco (via russimp/gltf crates)
- [ ] Export: OBJ, glTF
- [ ] Texture: PNG/JPEG loader, compression
- [ ] `rbxasset://` protocol: local asset server

**Time**: 4 days

---

### 15. Tooling & QA
- [ ] Debugger: breakpoints UI, call stack panel, watch variables
- [ ] Profiler: frame time, script CPU, memory
- [ ] Find/Replace UI
- [ ] Object Browser (class hierarchy, insert menu)
- [ ] Command Bar (execute Lua REPL)
- [ ] Conformance tests: 100+ Studio files
- [ ] Fuzzing: format parsers, Lua sandbox
- [ ] Benchmarks: render, physics, script

**Time**: 7 days

---

### 16. Network Improvements (Optional)
**Current**: Custom UDP, RustStudio-only  
**Options**:
- Keep custom (document as internal multiplayer)
- Port to real ENet (via enet-sys), still not Roblox-compatible
- **Realistic**: Custom OK untuk local/LAN multiplayer testing

**Decision**: Keep custom, focus on single-player parity first.

---

### 17. Cloud (Impossible Without Roblox)
❌ Cannot implement:
- Roblox login/OAuth
- Publish to Roblox
- Team Create (requires Roblox CRDT backend)
- DataStore cloud (HttpService cloud)
- Toolbox/Creator Store
- Avatar editor (Roblox catalog API)

**Alternative**: Document as "local Studio clone, no Roblox cloud integration"

---

## 📊 Realistic 100% Definition

**100% Local Studio Clone** (achievable):
- ✅ All file formats (`.rbxl`, `.rbxlx`, terrain)
- ✅ Full Luau API (services, events, datatypes)
- ✅ Physics complete (OBB, constraints, Humanoid, terrain)
- ✅ Rendering (GPU, PBR, GUI, particles, audio)
- ✅ Plugin system (API parity)
- ✅ Editor UI (Explorer, Properties, Viewport, Console, Script Editor, Animation Editor, Terrain Tools)
- ✅ Tooling (debugger, profiler, find/replace, command bar)
- ✅ Asset import/export

**What stays 0%** (Roblox proprietary):
- ❌ Cloud services (login, publish, Team Create, DataStore cloud, Toolbox)
- ❌ Roblox multiplayer protocol (use custom networking instead)

**Result**: ~90-95% Studio parity for **local development** (buat game, test, export), 100% untuk **offline workflow**.

---

## ⏱️ Timeline Summary

| Phase | Tasks | Time (1 dev) | Cumulative |
|---|---|---|---|
| **P0 Blockers** | 1-5 | 2 weeks | 2 weeks |
| **P1 Features** | 6-10 | 3 weeks | 5 weeks |
| **P2 Polish** | 11-15 | 2 weeks | 7 weeks |
| **QA & Docs** | Tests, guides | 1 week | 8 weeks |

**Aggressive (team 3-4)**: 3-4 weeks untuk P0+P1  
**Realistic solo**: 8 weeks untuk 90% parity

---

## 🚀 Execution Plan (Session Ini)

**Goal**: Finish P0 #1-3 (binary format, terrain, wire crates) — biggest impact

**Agents**:
1. **Binary format** — rewrite `binary.rs` conformance
2. **Terrain format** — research + implement Roblox voxel encoding
3. **Wire crates** — integrate physics/terrain/plugins ke GUI
4. **Luau services** — RunService, Players, UserInput, Tween

**Deliverables**:
- [ ] `.rbxl` files open perfectly di Roblox Studio
- [ ] Terrain kompatibel Studio
- [ ] GUI Play button jalankan physics + scripts
- [ ] 10+ services behavior working

**Expected parity after session**: ~55-60% (dari 30-40%)

---

Siap launch agents?
