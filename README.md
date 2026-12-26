# RustStudio: 100% Roblox Studio Clone

**Status**: 30-40% parity → targeting 90-95% (P0+P1 complete)  
**Platform**: Windows, Linux, macOS  
**Language**: Rust + Luau scripting  
**License**: MIT (non-commercial Studio clone)

---

## What Works Now (v0.3-dev)

✅ **Scene Graph**: 430 classes, 17 services, full DOM  
✅ **XML Format**: `.rbxlx` read/write (100% parity)  
✅ **Binary Format**: Custom `.rbxl` (P0: Roblox-compatible in progress)  
✅ **Luau Scripting**: mlua engine, basic API (P0: services expansion in progress)  
✅ **Physics**: Gravity, AABB collision (P0: OBB + constraints in progress)  
✅ **CLI Editor**: 18 commands (load/save/tree/properties/playtest)  
✅ **Terminal UI**: ratatui 3-panel (Explorer/Properties/Console)  
✅ **Desktop GUI**: egui 4-panel (P0: physics/terrain integration in progress)  
✅ **Terrain**: Custom voxel (P0: Roblox format in progress)  
✅ **Networking**: UDP custom protocol  
✅ **Plugins**: Lua sandbox, basic API  

---

## What's Coming (P0 Blockers - 2 weeks)

🚧 **Binary Format**: Wire-compatible `.rbxl`/`.rbxm` (open Studio files perfectly)  
🚧 **Terrain Format**: SmoothTerrain v3 voxel encoding  
🚧 **GUI Integration**: Play button = physics + scripts execute  
🚧 **Luau Services**: RunService, Players, Tween, UserInput, 10+ services  
🚧 **Physics OBB**: Rotation, constraints, Humanoid, terrain collision  

---

## What's Next (P1 Features - 3 weeks)

📅 **Renderer GPU**: wgpu hardware acceleration, 60 FPS 1000+ parts  
📅 **Script Lifecycle**: Auto-execute Script/LocalScript, frame scheduler  
📅 **Plugin System**: Full API, dock widgets, toolbar buttons  
📅 **GUI Rendering**: ScreenGui, TextLabel, Button, layouts  
📅 **Datatypes**: All 30+ Roblox types complete  

---

## Installation

### Prerequisites
- Rust 1.75+ (`rustup` recommended)
- Windows: Visual Studio Build Tools atau MinGW-w64
- Linux: `build-essential`, `pkg-config`, `libssl-dev`
- macOS: Xcode Command Line Tools

### Build from Source
```bash
git clone https://github.com/yourusername/ruststudio.git
cd RustStudio
cargo build --release --all

# Binaries in target/release/:
# - ruststudio (CLI)
# - rbx-editor (GUI)
# - rbx-tui (Terminal UI)
```

### Quick Start
```bash
# CLI mode
./target/release/ruststudio
> help
> load examples/baseplate.rbxlx
> tree
> playtest

# TUI mode
./target/release/rbx-tui

# GUI mode
./target/release/rbx-editor
```

---

## Usage Examples

### Create Simple Game
```lua
-- game.lua
local part = Instance.new("Part")
part.Size = Vector3.new(10, 1, 10)
part.Position = Vector3.new(0, 0, 0)
part.Anchored = true
part.BrickColor = BrickColor.new("Bright green")
part.Parent = workspace

local player = Instance.new("Part")
player.Size = Vector3.new(2, 5, 2)
player.Position = Vector3.new(0, 10, 0)
player.BrickColor = BrickColor.new("Bright blue")
player.Parent = workspace

-- Physics will make player fall onto platform
```

```bash
# Load and run
./ruststudio
> load game.lua
> save game.rbxlx
> playtest
# Player part falls, lands on platform
```

### Edit Existing Place
```bash
./ruststudio
> load MyGame.rbxlx
> get Workspace.Baseplate Position
# Output: 0, -0.5, 0
> set Workspace.Baseplate BrickColor "Bright red"
> save MyGame-modified.rbxlx
```

### Terrain Editing
```bash
> terrain fill box 0 0 0 64 32 64 grass
> terrain fill sphere 32 16 32 16 stone
> terrain clear
> save terrain-test.rbxlx
```

### GUI Workflow (rbx-editor)
1. **File → New** (create empty place)
2. **Insert → Part** (add to Workspace)
3. **Properties panel**: edit Position, Size, Color
4. **Play button**: run physics simulation
5. **Stop button**: reset to edit mode
6. **File → Save** as `.rbxlx` or `.rbxl`

---

## Architecture

```
RustStudio/
├── crates/
│   ├── rbx-core/          # Scene graph, 430 classes
│   ├── rbx-formats/       # .rbxl, .rbxlx, .rbxm serialization
│   ├── rbx-script/        # Luau engine (mlua), services API
│   ├── rbx-physics/       # Collision, constraints, Humanoid
│   ├── rbx-render/        # Software raster (P1: wgpu)
│   ├── rbx-terrain/       # Voxel system, mesh generation
│   ├── rbx-net/           # UDP multiplayer (custom protocol)
│   ├── rbx-plugins/       # Lua sandbox, plugin API
│   ├── rbx-reflect/       # Class metadata DB (430 classes)
│   ├── rbx-gui/           # egui desktop GUI
│   ├── rbx-cli/           # Command-line editor
│   └── rbx-editor/        # Main GUI application
├── analysis/              # Studio reverse engineering data
├── plugins/               # Lua plugin files
├── examples/              # Sample .rbxlx files
└── tests/                 # Conformance test suite
```

---

## Parity Matrix

| Feature | Studio | RustStudio | Priority |
|---|---|---|---|
| **File Formats** | | | |
| `.rbxlx` (XML) | ✅ | ✅ 100% | - |
| `.rbxl` (binary) | ✅ | 🚧 60% | P0 |
| `.rbxm` (model) | ✅ | 🚧 60% | P0 |
| **Scene Graph** | | | |
| 430+ classes | ✅ | ✅ 100% | - |
| Services | ✅ | ✅ 100% | - |
| Properties | ✅ | ✅ 95% | P1 |
| **Scripting** | | | |
| Luau execution | ✅ | ✅ 80% | P0 |
| Services API | ✅ | 🚧 40% | P0 |
| Events | ✅ | 🚧 50% | P0 |
| Datatypes | ✅ | 🚧 60% | P1 |
| **Physics** | | | |
| AABB collision | ✅ | ✅ 100% | - |
| OBB collision | ✅ | 🚧 0% | P0 |
| Constraints | ✅ | 🚧 20% | P0 |
| Humanoid | ✅ | 🚧 30% | P0 |
| Terrain collision | ✅ | 🚧 50% | P0 |
| **Rendering** | | | |
| Software raster | - | ✅ 100% | - |
| GPU accelerated | ✅ | ❌ 0% | P1 |
| PBR materials | ✅ | ❌ 0% | P1 |
| Lighting | ✅ | 🚧 20% | P1 |
| Shadows | ✅ | ❌ 0% | P1 |
| GUI rendering | ✅ | ❌ 0% | P1 |
| **Terrain** | | | |
| Voxel system | ✅ | ✅ 80% | - |
| Smooth terrain | ✅ | 🚧 60% | P0 |
| Materials | ✅ | ✅ 100% | - |
| Water | ✅ | 🚧 50% | P1 |
| **Editor UI** | | | |
| Explorer panel | ✅ | ✅ 90% | P0 |
| Properties panel | ✅ | 🚧 70% | P0 |
| Viewport 3D | ✅ | ✅ 80% | - |
| Script editor | ✅ | 🚧 40% | P1 |
| Toolbox | ✅ | ❌ 0% | P2 |
| **Plugins** | | | |
| Lua API | ✅ | 🚧 50% | P0 |
| Toolbar/dock | ✅ | 🚧 40% | P0 |
| **Multiplayer** | | | |
| Local server | ✅ | ✅ 100% | - |
| Roblox protocol | ✅ | ❌ 0% | ∞ |
| **Cloud** | | | |
| Team Create | ✅ | ❌ 0% | ∞ |
| Publish | ✅ | ❌ 0% | ∞ |
| DataStore cloud | ✅ | ❌ 0% | ∞ |

**Legend**: ✅ Done | 🚧 In Progress | ❌ Not Started | ∞ Impossible (Roblox proprietary)

---

## Limitations

**Will Never Support** (requires Roblox backend):
- ❌ Roblox login/OAuth
- ❌ Publish to Roblox
- ❌ Team Create (collaborative editing)
- ❌ Cloud DataStores
- ❌ Toolbox/Creator Store
- ❌ Avatar editor
- ❌ Roblox multiplayer protocol

**Workarounds**:
- **Publishing**: Export `.rbxl` → open Studio → publish manually
- **Multiplayer**: Use RustStudio custom UDP (LAN only)
- **DataStore**: Local file-based persistence
- **Assets**: Import local files (OBJ, glTF, PNG)

---

## Development Roadmap

### Phase 1: Core Parity (P0) — 2 weeks
- [x] XML format complete
- [ ] Binary format wire-compatible
- [ ] Terrain Roblox format
- [ ] GUI integrated (physics/terrain/plugins)
- [ ] Luau services (10+ services)
- [ ] Physics OBB + constraints

**Milestone**: Open any Studio `.rbxl`, edit, save, reopen in Studio lossless

### Phase 2: Feature Complete (P1) — 3 weeks
- [ ] GPU renderer (wgpu)
- [ ] Script lifecycle + scheduler
- [ ] Plugin system production
- [ ] GUI rendering (ScreenGui)
- [ ] All datatypes

**Milestone**: Build full games without Studio

### Phase 3: Polish (P2) — 2+ weeks
- [ ] Animation system
- [ ] Audio system (3D positional)
- [ ] Particles & effects
- [ ] Asset import/export
- [ ] Debugger UI
- [ ] Profiler

**Milestone**: Production-ready toolchain

---

## Contributing

**Current Status**: Solo development, targeting P0 completion.  
**Contribution guidelines**: TBD after P0 (architecture stable).

If you want to help:
1. Test conformance suite (once P0 done)
2. Report bugs with `.rbxl` files
3. Reverse-engineer missing Studio formats
4. Write plugins (test API surface)

---

## FAQ

**Q: Bakal support Team Create?**  
A: No. Team Create butuh Roblox CRDT backend (proprietary). RustStudio for local dev only.

**Q: Bisa publish ke Roblox?**  
A: Indirect: RustStudio → export `.rbxl` → open Studio → publish. No direct API.

**Q: Performance vs Studio?**  
A: Target 80-100% Studio speed (Rust fast, but Studio highly optimized). GPU render will close gap.

**Q: Luau compatibility?**  
A: Wire-compatible. Scripts yang jalan di Studio akan jalan di RustStudio (minus cloud services).

**Q: License/legal?**  
A: MIT license. Non-commercial clone, no Roblox code/assets used. Reverse-engineering for interoperability (legal under DMCA 1201f).

**Q: Why Rust?**  
A: Performance, safety, modern tooling. C++ alternative terlalu berat, C#/.NET dependency hell.

**Q: ETA 100%?**  
A: Realistic 90-95% dalam 8 weeks solo. 100% impossible (cloud features).

---

## Resources

- **Studio Docs**: https://create.roblox.com/docs
- **Luau Lang**: https://luau-lang.org/
- **mlua**: https://github.com/khvzak/mlua
- **egui**: https://github.com/emilk/egui
- **wgpu**: https://wgpu.rs/

---

**Built with ❤️ untuk yang gak suka Studio crash / mau offline toolchain.**
