# RustStudio — Prompt untuk Fitur yang Belum Selesai

Status saat ini: core CLI/TUI editor sudah jalan (scene graph, `.rbxlx`/`.rbxl` read+write, Luau basic, physics basic, 430-class reflection, CLI + TUI).
Sisa 20% menuju parity penuh Roblox Studio ada di bawah. Copy-paste salah satu prompt ke session baru di desktop Linux/Windows/macOS (bukan Termux).

---

## PROMPT 1: Desktop GUI Native (egui cross-platform)

```
Build native desktop GUI for RustStudio using egui/eframe that works on Linux/Windows/Mac (NOT Termux).

REQUIREMENTS:
1. 4-panel layout matching Roblox Studio:
   - Left: Explorer (tree view, expand/collapse, icons per class)
   - Right: Properties (editable fields: text, number, bool, vector3, color picker)
   - Center: 3D Viewport (software rasterizer from rbx-render, orbit camera, click-to-select)
   - Bottom: Output + Script Editor tabs

2. Top toolbar: Play/Stop (physics playtest), Save/Open, New Place, Settings

3. Features:
   - Drag-drop instances in tree
   - Multi-select (Ctrl+click)
   - Undo/Redo (Ctrl+Z/Y)
   - Property editing with type-aware widgets
   - Viewport rendering: draw AABBs for Parts, grid ground, selection outline
   - Script editor: basic syntax highlighting, Run button

4. Integration:
   - Use rbx-core Scene
   - Use rbx-formats load/save
   - Use rbx-script for Run Script
   - Use rbx-physics for playtest
   - Use rbx-render for viewport

5. Build:
   - Target: x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, x86_64-apple-darwin
   - Dependencies: eframe 0.24, egui_extras (color picker), rfd (file dialog)
   - Binary size: aim for <10 MB

DELIVERABLES:
- crates/rbx-gui-desktop/ with src/main.rs + modules
- Working on Linux first, then Windows cross-compile
- Screenshots/demo video
- User guide

LOCATION: /sdcard/RustStudio/
BUILD ON: Desktop/laptop (not Termux Android)
```

---

## PROMPT 2: Networking (ENet Client/Server)

```
Implement multiplayer networking for RustStudio using ENet (like Roblox).

REQUIREMENTS:
1. Create crates/rbx-net/ with:
   - ENet wrapper (use enet-sys or rust-enet crate)
   - Client: connect to server, send/receive packets
   - Server: host game, manage clients, replicate instances
   - Replication: sync Scene changes (create/delete/property updates)

2. Protocol:
   - GameUpdatePacket: position, velocity, properties
   - Replication: ownership (server/client), FilteringEnabled logic
   - Events: Remotes (RemoteEvent, RemoteFunction)

3. CLI commands:
   - server <port> — Start server
   - connect <host:port> — Join as client
   - disconnect — Leave

4. Integration:
   - Scene diff/patch system (detect changes since last sync)
   - Packet serialization (msgpack or custom binary)
   - 60 FPS replication tick

5. Test:
   - Run server on one terminal
   - Connect 2 clients
   - Create part on client 1, verify it appears on client 2
   - Move part, see position replicate

DELIVERABLES:
- crates/rbx-net/ (~800 LOC)
- CLI integration (server/connect commands)
- Test script demonstrating replication
- Documentation (networking guide)

DEPENDENCIES: enet-sys, msgpack or bincode
```

---

## PROMPT 3: Plugin System

```
Implement Roblox-like plugin API for RustStudio.

REQUIREMENTS:
1. Plugin loader in crates/rbx-plugins/:
   - Load .rbxm files (models with Script/LocalScript)
   - Sandbox Lua environment (limited os/io)
   - Plugin API: PluginToolbar, PluginButton, PluginGui, Mouse

2. API surface (Lua):
   - plugin:CreateToolbar(name) -> toolbar
   - toolbar:CreateButton(name, tooltip, icon) -> button
   - button.Click:Connect(function() ... end)
   - plugin:CreateDockWidgetPluginGui(id, info) -> gui
   - game:GetService("Selection"):Get()
   - game:GetService("ChangeHistoryService"):SetWaypoint(name)

3. Built-in plugins directory:
   - plugins/Explorer.rbxm
   - plugins/Properties.rbxm
   - plugins/Terrain.rbxm (stub)

4. CLI command:
   - plugin load <path> — Load plugin
   - plugin list — Show loaded plugins
   - plugin unload <name> — Unload

5. Security:
   - Whitelist safe Lua functions only
   - No filesystem access outside workspace
   - Resource limits (memory, CPU time)

DELIVERABLES:
- crates/rbx-plugins/ (~600 LOC)
- Example plugin (HelloWorld.rbxm)
- CLI integration
- Plugin development guide

DEPENDENCIES: rbx-script (Lua engine), rbx-formats (.rbxm loader)
```

---

## PROMPT 4: Terrain Voxel System

```
Implement Roblox-like terrain voxels (4x4x4 studs) for RustStudio.

REQUIREMENTS:
1. Create crates/rbx-terrain/:
   - Voxel grid: 3D array of MaterialId (0=Air, 1=Grass, 2=Stone, etc.)
   - Chunk system: 16x16x16 voxel chunks for memory efficiency
   - Occupancy: 0-255 for smooth terrain transitions

2. Data structures:
   struct TerrainChunk { voxels: [u8; 16*16*16], materials: [MaterialId; 16*16*16] }
   struct TerrainRegion { chunks: HashMap<ChunkPos, TerrainChunk>, origin: Vec3 }

3. API:
   - terrain.set_voxel(x, y, z, material, occupancy)
   - terrain.get_voxel(x, y, z) -> (material, occupancy)
   - terrain.fill_box(min, max, material)
   - terrain.fill_sphere(center, radius, material)
   - terrain.smooth(region)

4. Physics integration:
   - Ray-voxel intersection (DDA algorithm)
   - AABB-voxel collision for rbx-physics
   - Heightmap sampling for fast ground check

5. Rendering (rbx-render integration):
   - Generate mesh from voxel grid (marching cubes or simple boxes)
   - Grass/stone textures (vertex colors)
   - Draw in viewport

6. Serialization:
   - Save to .rbxlx as <Terrain> instance with VoxelData property
   - RLE compression for sparse regions

7. CLI commands:
   - terrain create — Add Terrain to Workspace
   - terrain fill box <material> <x1 y1 z1> <x2 y2 z2>
   - terrain fill sphere <material> <x y z> <radius>
   - terrain clear — Remove all terrain

DELIVERABLES:
- crates/rbx-terrain/ (~1,200 LOC)
- Physics + render integration
- CLI commands
- Example terrain scene
- Terrain guide

DEPENDENCIES: rbx-physics (collision), rbx-render (mesh generation)
```

---

## PROMPT 5: Advanced Rendering (PBR + Mesh)

```
Upgrade rbx-render from software rasterizer stub to real 3D renderer.

REQUIREMENTS:
1. Replace software rasterizer with wgpu (or OpenGL via glium):
   - Hardware-accelerated rendering
   - Shader pipeline (vertex + fragment shaders)
   - Z-buffer, backface culling

2. Mesh support:
   - Load Part as cube mesh (vertices + indices)
   - Support SpecialMesh (sphere, cylinder, wedge)
   - Load MeshPart (OBJ/glTF via russimp or gltf crate)

3. PBR materials:
   - Roughness, metallic, albedo
   - Normal maps, specular
   - Material enum (Plastic, Metal, Wood, Grass, etc.) with presets

4. Lighting:
   - Directional light (sun)
   - Point lights (dynamic)
   - Ambient + shadows (shadow mapping)

5. Skybox:
   - Cubemap for sky
   - Default gradient sky

6. Camera:
   - Perspective projection (FOV, near, far)
   - Orbit controls (existing)
   - Fly mode (WASD + mouse)

7. Integration:
   - Extract meshes from Scene (BasePart → AABB mesh, MeshPart → custom mesh)
   - Render loop at 60 FPS
   - Click-to-select via ray-mesh intersection

DELIVERABLES:
- Rewrite crates/rbx-render/ (~2,000 LOC)
- Shaders (WGSL or GLSL)
- Example scene with 100+ parts rendering smoothly
- Performance: 60 FPS with 1000 parts

DEPENDENCIES: wgpu 0.18 (or glium 0.34), gltf, russimp
BUILD TARGET: Desktop only (OpenGL/Vulkan/Metal)
```

---

## COMBINED PROMPT (All 5 at Once)

```
Complete RustStudio to 100% parity with Roblox Studio by implementing:

1. DESKTOP GUI (egui): 4-panel layout, viewport, tree, properties, toolbar
2. NETWORKING (ENet): Client/server replication, multiplayer support
3. PLUGINS (Lua sandbox): Load .rbxm, PluginToolbar API, security
4. TERRAIN (Voxels): 4x4x4 chunks, fill box/sphere, physics + render
5. RENDERING (wgpu): PBR materials, mesh loading, lighting, shadows

CONSTRAINTS:
- Build on Linux/Windows desktop (not Termux)
- Use existing RustStudio crates (rbx-core, rbx-formats, rbx-script, rbx-physics)
- Target: single binary <50 MB, 60 FPS rendering
- Timeline: 2-4 weeks for one developer

DELIVERABLES:
- 5 new crates (rbx-gui-desktop, rbx-net, rbx-plugins, rbx-terrain, upgraded rbx-render)
- Integrated desktop app binary
- Full documentation + examples
- 100% feature parity with Roblox Studio

START: Use /sdcard/RustStudio/ as base, build on powerful desktop/laptop
```

---

## Priority Order (rekomendasi step-by-step)

1. Desktop GUI (paling visible, user experience boost)
2. Advanced Rendering (viewport jadi usable)
3. Terrain (major feature parity)
4. Plugins (extensibility)
5. Networking (multiplayer, final 20%)
