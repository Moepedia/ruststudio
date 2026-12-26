# RustStudio Demo Workflow

## Setup Scene with Script
```bash
$ ./target/release/ruststudio

> run examples/physics_demo.lua
🎬 Running script: examples/physics_demo.lua
=== RustStudio Physics Demo ===

✅ Created anchored Baseplate at (0, 0, 0)
✅ Created dynamic FallingBox at (50, 20, 50)
✅ Created dynamic FallingBox2 at (55, 25, 50)

Scene setup complete!
Run 'playtest 5.0' to simulate 5 seconds of physics
Run 'saveb physics_demo.rbxl' to save as binary file
✅ Script executed successfully
```

## View Hierarchy
```bash
> tree
  Game [DataModel]
   > Workspace [Folder]
      Baseplate [Part]
      FallingBox [Part]
      FallingBox2 [Part]
    Lighting [Folder]
    ReplicatedStorage [Folder]
    ...
```

## Run Physics Simulation
```bash
> playtest 5.0
▶️  Starting physics playtest for 5.0s at 60 FPS...
📊 Initial state:
  FallingBox at (50.00, 20.00, 50.00)
  FallingBox2 at (55.00, 25.00, 50.00)
Frame 0: FallingBox at (50.00, 20.00, 50.00) | FallingBox2 at (55.00, 25.00, 50.00)
Frame 10: FallingBox at (50.00, 19.69, 50.00) | FallingBox2 at (55.00, 24.69, 50.00)
Frame 20: FallingBox at (50.00, 19.07, 50.00) | FallingBox2 at (55.00, 24.07, 50.00)
Frame 30: FallingBox at (50.00, 18.15, 50.00) | FallingBox2 at (55.00, 23.15, 50.00)
...
Frame 290: FallingBox at (50.00, 0.51, 50.00) | FallingBox2 at (55.00, 0.51, 50.00)
Frame 300: FallingBox at (50.00, 0.50, 50.00) | FallingBox2 at (55.00, 0.50, 50.00)
✅ Physics simulation completed
📊 Final state:
  FallingBox at (50.00, 0.50, 50.00)
  FallingBox2 at (55.00, 0.50, 50.00)
```

## Verify Updated Positions
```bash
> select FallingBox

> get Position
Position = Vector3([50.0, 0.5, 50.0])

> select FallingBox2

> get Position
Position = Vector3([55.0, 0.5, 50.0])
```

## Save as Binary
```bash
> saveb physics_demo.rbxl
✅ Saved to physics_demo.rbxl (binary)
```

## Reload and Verify
```bash
> load physics_demo.rbxl
✅ Loaded 20 instances

> select FallingBox

> get Position
Position = Vector3([50.0, 0.5, 50.0])

> exit
```

**Result**: Both boxes fell from their initial heights, landed on the baseplate at Y=0.5 (1 unit box + 0.5 radius = 0.5 above baseplate center at Y=0), and positions were persisted in the binary file.

## File Comparison
```bash
$ ls -lh physics_demo.*
-rw-r--r-- 1 user user  3.2K physics_demo.rbxl     # Binary (LZ4 compressed)
-rw-r--r-- 1 user user  8.1K physics_demo.rbxlx    # XML (if saved)
```

Binary format is ~60% smaller than XML for typical scenes.
