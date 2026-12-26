# RustStudio Testing Suite

**Purpose**: Verify 100% parity dengan Roblox Studio via conformance tests

---

## Test Categories

### 1. Binary Format Conformance
**Goal**: `.rbxl`/`.rbxm` files interoperable Studio ↔ RustStudio

Tests:
- [ ] `baseplate.rbxl` - minimal place (Workspace, Lighting, Camera)
- [ ] `complex-refs.rbxl` - 100+ instances, ObjectValue refs, circular parent
- [ ] `terrain.rbxl` - terrain 64x64x64 voxels mixed materials
- [ ] `gui-heavy.rbxl` - ScreenGui, 50+ TextLabel/Button nested
- [ ] `script-refs.rbxl` - Script/LocalScript/ModuleScript dengan require()
- [ ] `unions.rbxl` - UnionOperation, NegateOperation (CSG)
- [ ] `mesh.rbxl` - MeshPart, SpecialMesh custom geometry
- [ ] `sound.rbxl` - Sound instances, SoundGroup
- [ ] `animation.rbxl` - Humanoid, Animator, KeyframeSequence
- [ ] `constraints.rbxl` - Weld, Motor6D, Hinge, Spring, BallSocket

**Commands**:
```powershell
# Roundtrip test
cargo run --release --bin ruststudio -- load tests/baseplate.rbxl
cargo run --release --bin ruststudio -- save tests/baseplate-roundtrip.rbxl

# Open di Studio, verify identical
# Automated: binary diff (sort instances by GUID first)
```

---

### 2. Terrain Format
**Goal**: Terrain visible & editable di Studio

Tests:
- [ ] Create 32x32x32 grass cube → save → open Studio → see green cube
- [ ] Create mixed material (grass top, stone sides) → verify materials
- [ ] Studio terrain → load RustStudio → edit → save → verify Studio
- [ ] Large terrain (256x256x64) compression test

**Commands**:
```powershell
cargo run --release --bin ruststudio
> terrain fill box 0 0 0 32 32 32 grass
> save tests/terrain-grass.rbxlx
# Open Studio, verify
```

---

### 3. GUI Integration (Play Mode)
**Goal**: Physics + scripts execute from GUI

Tests:
- [ ] Place dengan falling Part → Play → Part falls with gravity
- [ ] Script dengan `task.wait(1) print("done")` → Play → see output after 1s
- [ ] Terrain collision → Part on terrain → Play → Part stops at terrain surface
- [ ] Plugin loaded → toolbar button appears → click → callback fires

**Manual test**:
```powershell
cargo run --release --bin rbx-editor
# GUI: File → Open → tests/physics-test.rbxlx
# Click Play → verify Part moves
```

---

### 4. Luau API
**Goal**: Scripts use full service API

Test scripts:
```lua
-- tests/services/runservice.lua
local runs = 0
game:GetService("RunService").Heartbeat:Connect(function(dt)
    runs = runs + 1
    print("Frame", runs, "dt", dt)
    if runs >= 60 then
        print("✅ RunService OK")
    end
end)
```

```lua
-- tests/services/players.lua
local Players = game:GetService("Players")
print("LocalPlayer:", Players.LocalPlayer)
print("GetPlayers:", #Players:GetPlayers())
Players.PlayerAdded:Connect(function(player)
    print("Player joined:", player.Name)
end)
```

```lua
-- tests/services/tween.lua
local TweenService = game:GetService("TweenService")
local part = Instance.new("Part")
part.Position = Vector3.new(0, 10, 0)
part.Parent = workspace

local tween = TweenService:Create(
    part,
    TweenInfo.new(2, Enum.EasingStyle.Linear),
    {Position = Vector3.new(0, 0, 0)}
)
tween:Play()
tween.Completed:Connect(function()
    print("✅ Tween complete, final pos:", part.Position)
end)
```

**Run**:
```powershell
cargo run --release --bin ruststudio
> load tests/services/runservice.lua
> playtest
```

---

### 5. Physics
**Goal**: Accurate collision, constraints, Humanoid

Tests:
- [ ] AABB collision: 2 non-rotated parts collide → bounce
- [ ] OBB collision: rotated parts (CFrame.Angles) collide correctly
- [ ] Terrain collision: Part falls onto terrain → stops at surface
- [ ] Raycast: `Workspace:Raycast(origin, direction)` returns hit
- [ ] Humanoid walk: Character moves on input
- [ ] Weld constraint: 2 parts welded → move together
- [ ] Motor6D: animated joint rotation

**Script**:
```lua
-- tests/physics/raycast.lua
local origin = Vector3.new(0, 100, 0)
local direction = Vector3.new(0, -200, 0)
local result = workspace:Raycast(origin, direction)

if result then
    print("✅ Hit:", result.Instance.Name, "at", result.Position)
else
    print("❌ No hit")
end
```

---

### 6. Render (Phase 2 - wgpu)
**Goal**: GPU accelerated, 60 FPS dengan 1000+ parts

Tests (deferred to P1):
- [ ] 1000 parts visible, smooth camera orbit
- [ ] PBR materials: Metal vs Plastic shading difference
- [ ] Lighting: directional sun, shadow mapping
- [ ] GUI rendering: ScreenGui overlay correct Z-order
- [ ] Terrain mesh: smooth voxel surface, LOD transitions

---

### 7. Plugin System
**Goal**: Plugins modify scene, create UI

Test plugins:
```lua
-- tests/plugins/HelloWorld.lua
local toolbar = plugin:CreateToolbar("Test")
local button = toolbar:CreateButton("Say Hi", "Print hello", "icon.png")

button.Click:Connect(function()
    print("Hello from plugin!")
    local part = Instance.new("Part")
    part.Name = "PluginPart"
    part.Parent = workspace
end)
```

**Load**:
```powershell
# Copy plugin ke plugins/
cp tests/plugins/HelloWorld.lua plugins/
cargo run --release --bin rbx-editor
# GUI: Plugins → Reload → verify "Test" toolbar appears
```

---

## Conformance Benchmarks

Target performance (desktop i5/Ryzen 5, integrated GPU):

| Metric | Studio | RustStudio Target |
|---|---|---|
| Load 10MB `.rbxl` | 2-3s | <5s |
| Save 10MB `.rbxl` | 1-2s | <3s |
| Render 1000 parts | 60 FPS | 30+ FPS (software), 60 FPS (wgpu) |
| Physics 500 parts | 60 FPS | 30+ FPS |
| Script execution 10k ops/s | baseline | 80%+ baseline |

---

## CI/CD (Future)

```yaml
# .github/workflows/conformance.yml
name: Conformance Tests
on: [push, pull_request]

jobs:
  test:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v3
      - uses: dtolnay/rust-toolchain@stable
      - name: Build
        run: cargo build --release --all
      - name: Conformance suite
        run: |
          cargo test --release --all
          ./tests/conformance-runner.ps1
      - name: Upload artifacts
        uses: actions/upload-artifact@v3
        with:
          name: test-places
          path: tests/*.rbxl
```

---

## Manual QA Checklist

Before release:
- [ ] All 10 binary format tests pass
- [ ] Terrain creates/edits correctly in Studio
- [ ] GUI Play mode runs physics + scripts
- [ ] 10+ services API tests pass
- [ ] Physics collision accurate (AABB + OBB)
- [ ] Plugins load and modify scene
- [ ] No crashes on malformed `.rbxl` (fuzzing)
- [ ] Memory usage <2GB for large place (10k instances)
- [ ] Startup time <5s

---

Ready untuk automated runner setelah agents selesai!
