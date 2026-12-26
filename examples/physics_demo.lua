-- RustStudio Example: Falling Box Physics Demo
-- This script creates a scene with physics simulation

print("=== RustStudio Physics Demo ===")
print("")

-- Create a baseplate (anchored ground)
local baseplate = Instance.new("Part")
baseplate.Name = "Baseplate"
baseplate.Size = Vector3.new(100, 1, 100)
baseplate.Position = Vector3.new(0, 0, 0)
baseplate.Anchored = true
baseplate.CanCollide = true
baseplate.Parent = workspace

print("✅ Created anchored Baseplate at (0, 0, 0)")

-- Create a falling box
local box = Instance.new("Part")
box.Name = "FallingBox"
box.Size = Vector3.new(2, 2, 2)
box.Position = Vector3.new(50, 20, 50)
box.Anchored = false
box.CanCollide = true
box.Parent = workspace

print("✅ Created dynamic FallingBox at (50, 20, 50)")

-- Create another box at different position
local box2 = Instance.new("Part")
box2.Name = "FallingBox2"
box2.Size = Vector3.new(2, 2, 2)
box2.Position = Vector3.new(55, 25, 50)
box2.Anchored = false
box2.CanCollide = true
box2.Parent = workspace

print("✅ Created dynamic FallingBox2 at (55, 25, 50)")

print("")
print("Scene setup complete!")
print("Run 'playtest 5.0' to simulate 5 seconds of physics")
print("Run 'saveb physics_demo.rbxl' to save as binary file")
