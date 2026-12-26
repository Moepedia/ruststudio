//! Integration tests for `rbx-script` against the `rbx-core` Scene contract.

use std::cell::RefCell;
use std::rc::Rc;

use rbx_core::{Scene, Value as RbxValue};
use rbx_script::{ScriptEngine, ScriptValue};

fn engine_with_services() -> (ScriptEngine, Rc<RefCell<Scene>>) {
    ScriptEngine::from_scene(Scene::with_services()).expect("failed to create ScriptEngine")
}

fn run_bool(engine: &ScriptEngine, source: &str) -> bool {
    match engine.execute(source).expect("script failed") {
        ScriptValue::Bool(b) => b,
        other => panic!("expected bool, got {other:?}"),
    }
}

#[test]
fn part_creation_and_scene_properties() {
    let (engine, scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local part = Instance.new("Part", workspace)
        part.Name = "SpawnPart"
        part.Position = Vector3.new(10, 20, 30)
        part.Anchored = true
        part.Color = Color3.fromRGB(255, 0, 0)
        local found = workspace:FindFirstChild("SpawnPart")
        assert(found ~= nil)
        assert(found == part)
        assert(found.Position == Vector3.new(10, 20, 30))
        assert(found.Anchored == true)
        assert(found.Color.R == 1 and found.Color.G == 0 and found.Color.B == 0)
        return found.ClassName == "Part" and part:IsA("BasePart") and part:IsA("Instance")
    "#,
    );
    assert!(ok);

    let s = scene.borrow();
    let ws = s.get_service("Workspace").expect("workspace service");
    let part = s.find_child(ws, "SpawnPart").expect("part in scene");
    assert_eq!(s.get(part).unwrap().class_name, "Part");
    assert_eq!(
        s.get_property(part, "Position"),
        Some(&RbxValue::Vector3([10.0, 20.0, 30.0]))
    );
    assert_eq!(s.get_property(part, "Anchored"), Some(&RbxValue::Bool(true)));
    let color = s.get_property(part, "Color").unwrap();
    match color {
        RbxValue::Color3([r, g, b]) => {
            assert!((r - 1.0).abs() < 1e-5 && g.abs() < 1e-5 && b.abs() < 1e-5);
        }
        other => panic!("unexpected Color value: {other:?}"),
    }
}

#[test]
fn read_only_class_name_and_name_sync() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local p = Instance.new("Part")
        local failed = pcall(function() p.ClassName = "Model" end)
        assert(not failed, "ClassName should be read-only")
        p.Name = "Renamed"
        assert(p.ClassName == "Part")
        assert(p.Name == "Renamed")
        return true
    "#,
    );
    assert!(ok);
}

#[test]
fn parenting_children_detach_and_cycles() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local model = Instance.new("Model", workspace)
        model.Name = "Holder"
        local a = Instance.new("Part")
        a.Name = "A"
        local b = Instance.new("Part")
        b.Name = "B"
        a.Parent = model
        b.Parent = model
        assert(a.Parent == model)
        local kids = model:GetChildren()
        assert(#kids == 2)
        assert(model:FindFirstChild("A") == a)
        assert(model:FindFirstChild("B") == b)
        local descendants = model:GetDescendants()
        assert(#descendants == 2)
        -- detach via nil (documented detach semantics)
        a.Parent = nil
        assert(a.Parent == nil)
        assert(model:FindFirstChild("A") == nil)
        assert(workspace:FindFirstChild("A") == nil)
        -- cycles are rejected
        local cycle = pcall(function() model.Parent = b end)
        assert(not cycle, "cycle must fail")
        return model:FindFirstChildOfClass("Part") == b
    "#,
    );
    assert!(ok);
}

#[test]
fn find_first_child_variants_and_wait_for_child() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local folder = Instance.new("Folder", workspace)
        folder.Name = "Stuff"
        local model = Instance.new("Model", folder)
        model.Name = "Nested"
        local part = Instance.new("Part", model)
        part.Name = "DeepPart"
        assert(folder:FindFirstChild("DeepPart") == nil)
        assert(folder:FindFirstChild("DeepPart", true) == part)
        assert(folder:FindFirstChildWhichIsA("BasePart", true) == part)
        assert(folder:FindFirstChildOfClass("Model") == model)
        assert(folder:WaitForChild("Nested") == model)
        local missing = pcall(function() folder:WaitForChild("Nope") end)
        assert(not missing)
        return part:GetFullName():find("DeepPart") ~= nil
    "#,
    );
    assert!(ok);
    let _ = &engine;
    let logs = engine.logs();
    assert!(logs.is_empty(), "no logs expected: {logs:?}");
}

#[test]
fn destroy_removes_subtree_and_workspace_child_lookup() {
    let (engine, scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local model = Instance.new("Model", workspace)
        model.Name = "Tower"
        local p1 = Instance.new("Part", model)
        p1.Name = "Floor1"
        local p2 = Instance.new("Part", p1)
        p2.Name = "Floor2"
        assert(workspace.Tower == model)
        model:Destroy()
        assert(workspace:FindFirstChild("Tower") == nil)
        assert(workspace:FindFirstChild("Floor1", true) == nil)
        assert(p1.Parent == nil)
        return true
    "#,
    );
    assert!(ok);
    let s = scene.borrow();
    let ws = s.get_service("Workspace").unwrap();
    assert!(s.find_child(ws, "Tower").is_none());
}

#[test]
fn clone_and_clear_all_children() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local model = Instance.new("Model", workspace)
        model.Name = "Original"
        local p = Instance.new("Part", model)
        p.Name = "Child"
        p.Position = Vector3.new(1, 2, 3)
        local copy = model:Clone()
        assert(copy ~= model)
        assert(copy.Name == "Original")
        assert(copy.Parent == nil)
        assert(copy:FindFirstChild("Child") ~= nil)
        assert(copy.Child.Position == Vector3.new(1, 2, 3))
        assert(copy:FindFirstChild("Child") ~= p)
        copy.Parent = workspace
        model:ClearAllChildren()
        assert(#model:GetChildren() == 0)
        assert(copy:FindFirstChild("Child") ~= nil)
        return true
    "#,
    );
    assert!(ok);
}

#[test]
fn attributes_round_trip() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local p = Instance.new("Part")
        assert(p:GetAttribute("Missing") == nil)
        p:SetAttribute("Health", 100)
        p:SetAttribute("Label", "spawn")
        p:SetAttribute("Offset", Vector3.new(0, 5, 0))
        assert(p:GetAttribute("Health") == 100)
        assert(p:GetAttribute("Label") == "spawn")
        assert(p:GetAttribute("Offset") == Vector3.new(0, 5, 0))
        p:SetAttribute("Health", nil)
        assert(p:GetAttribute("Health") == nil)
        return true
    "#,
    );
    assert!(ok);
}

#[test]
fn vector3_vector2_color3_cframe_udim_and_enum() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local a = Vector3.new(1, 2, 3)
        local b = Vector3.new(4, 5, 6)
        assert(a + b == Vector3.new(5, 7, 9))
        assert(b - a == Vector3.new(3, 3, 3))
        assert(a * 2 == Vector3.new(2, 4, 6))
        assert(2 * a == Vector3.new(2, 4, 6))
        assert(a * b == Vector3.new(4, 10, 18))
        assert(b / 2 == Vector3.new(2, 2.5, 3))
        assert(-a == Vector3.new(-1, -2, -3))
        assert(a:Dot(b) == 32)
        assert(a:Cross(b) == Vector3.new(-3, 6, -3))
        assert(Vector3.new(3, 4, 0).Magnitude == 5)
        assert(Vector3.new(0, 0, -2).Unit == Vector3.new(0, 0, -1))
        assert(a:Lerp(b, 0.5) == Vector3.new(2.5, 3.5, 4.5))
        assert(math.abs(a:Distance(b) - math.sqrt(27)) < 0.0001)
        assert(tostring(a) == "1, 2, 3")
        assert(typeof(a) == "Vector3")

        local v2 = Vector2.new(3, 4)
        assert(v2.X == 3 and v2.Y == 4 and v2.Magnitude == 5)
        assert(v2 + Vector2.new(1, 1) == Vector2.new(4, 5))
        assert(v2 * 2 == Vector2.new(6, 8))
        assert(typeof(v2) == "Vector2")

        local c = Color3.new(0.5, 0.25, 1)
        assert(c.R == 0.5 and c.G == 0.25 and c.B == 1)
        local rgb = Color3.fromRGB(255, 128, 0)
        assert(math.abs(rgb.R - 1) < 0.001 and math.abs(rgb.G - 128/255) < 0.001)
        assert(Color3.new(1, 0, 0) == Color3.fromRGB(255, 0, 0))
        assert(typeof(c) == "Color3")

        local cf = CFrame.new(1, 2, 3)
        assert(cf.X == 1 and cf.Y == 2 and cf.Z == 3)
        assert(cf.Position == Vector3.new(1, 2, 3))
        assert((cf + Vector3.new(1, 0, 0)).Position == Vector3.new(2, 2, 3))
        assert(cf * Vector3.new(1, 1, 1) == Vector3.new(2, 3, 4))
        assert(typeof(cf) == "CFrame")

        local u = UDim.new(0.5, 10)
        assert(u.Scale == 0.5 and u.Offset == 10)
        local u2 = UDim2.new(0.25, 5, 0.75, 15)
        assert(u2.X.Scale == 0.25 and u2.X.Offset == 5)
        assert(u2.Y.Scale == 0.75 and u2.Y.Offset == 15)
        assert(u2.Width.Scale == 0.25 and u2.Height.Offset == 15)
        assert(typeof(u2) == "UDim2")

        local bc = BrickColor.new("Bright red")
        assert(bc.Name == "Bright red")
        assert(bc.Color.R > 0.7 and bc.Color.G < 0.3)
        assert(BrickColor.new("Bright red") == BrickColor.new("Bright red"))
        assert(BrickColor.new("Bright red") ~= BrickColor.new("Bright blue"))
        assert(typeof(bc) == "BrickColor")

        assert(Enum.Material.Plastic == Enum.Material.Plastic)
        assert(Enum.Material.Plastic ~= Enum.Material.Grass)
        assert(tostring(Enum.Material.Plastic) == "Enum.Material.Plastic")
        assert(Enum.NormalId.Top.Name == "Top")
        assert(Enum.KeyCode.E == Enum.KeyCode.E)
        assert(Enum.KeyCode.E ~= Enum.KeyCode.Q)
        assert(typeof(Enum.Material.Plastic) == "EnumItem")
        return true
    "#,
    );
    assert!(ok);
}

#[test]
fn cframe_udim2_and_enum_round_trip_through_properties() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local part = Instance.new("Part", workspace)
        part.CFrame = CFrame.new(7, 8, 9)
        assert(part.CFrame.Position == Vector3.new(7, 8, 9))
        assert(part.CFrame.X == 7 and part.CFrame.Y == 8 and part.CFrame.Z == 9)

        local frame = Instance.new("Frame", workspace)
        frame.Size = UDim2.new(0.5, 20, 0.25, 10)
        local size = frame.Size
        assert(size.X.Scale == 0.5 and size.X.Offset == 20)
        assert(size.Y.Scale == 0.25 and size.Y.Offset == 10)

        part.Material = Enum.Material.Neon
        assert(part.Material == Enum.Material.Neon)
        assert(part.Material ~= Enum.Material.Plastic)

        local other = Instance.new("Part", workspace)
        other.Name = "Other"
        part.Target = other
        assert(part.Target == other)

        part.Tags = { "a", "b", "c" }
        assert(#part.Tags == 3 and part.Tags[2] == "b")
        part.Info = { speed = 10, label = "fast" }
        assert(part.Info.speed == 10 and part.Info.label == "fast")
        return true
    "#,
    );
    assert!(ok);
}

#[test]
fn task_scheduling_and_simulated_time() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r##"
        local order = {}
        local t0 = time()
        local dt = task.wait(0.5)
        assert(dt == 0.5)
        assert(time() - t0 == 0.5)

        task.spawn(function(a, b) table.insert(order, a + b) end, 2, 3)
        task.defer(function() table.insert(order, "deferred") end)
        task.delay(1, function() table.insert(order, "delayed") end)
        wait(0.25)
        spawn(function() table.insert(order, "spawned") end)
        delay(0.25, function() table.insert(order, "legacy delay") end)

        assert(order[1] == 5)
        assert(order[2] == "deferred")
        assert(order[3] == "delayed")
        assert(order[4] == "spawned")
        assert(order[5] == "legacy delay")
        assert(time() >= 1.0)

        -- pcall / error handling
        local ok, err = pcall(function() error("kaboom") end)
        assert(not ok and tostring(err):find("kaboom") ~= nil)

        -- pairs / ipairs / next / select / typeof still work
        local sum = 0
        for i, v in ipairs({10, 20, 30}) do sum = sum + i * v end
        assert(sum == 140)
        local keys = 0
        for k, v in pairs({a = 1, b = 2}) do keys = keys + 1 end
        assert(keys == 2)
        assert(next({}) == nil)
        assert(select("#", 1, 2, 3) == 3)
        assert(typeof(1) == "number" and typeof("x") == "string" and typeof(nil) == "nil")

        -- task errors don't abort the caller
        task.spawn(function() error("background failure") end)
        return true
    "##,
    );
    assert!(ok);
}

#[test]
fn changed_event_connect_once_and_disconnect() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local p = Instance.new("Part", workspace)
        local props = {}
        local conn = p.Changed:Connect(function(prop)
            table.insert(props, prop)
        end)
        p.Name = "First"
        p.Position = Vector3.new(1, 1, 1)
        p.Anchored = true
        assert(#props == 3)
        assert(props[1] == "Name")
        assert(props[2] == "Position")
        assert(props[3] == "Anchored")
        assert(conn.Connected == true)
        conn:Disconnect()
        assert(conn.Connected == false)
        p.Name = "Second"
        assert(#props == 3)

        local onceCount = 0
        p.Changed:Once(function(prop)
            onceCount = onceCount + 1
        end)
        p.Name = "Third"
        p.Name = "Fourth"
        assert(onceCount == 1)

        local parentProps = 0
        p.Changed:Connect(function(prop)
            if prop == "Parent" then parentProps = parentProps + 1 end
        end)
        p.Parent = nil
        assert(parentProps == 1)

        local changedFn = function() end
        p.Changed:Connect(changedFn)
        local same = true
        return same and props[1] == "Name"
    "#,
    );
    assert!(ok);
}

#[test]
fn print_warn_logs_and_clear() {
    let (engine, _scene) = engine_with_services();
    engine
        .execute(
            r#"
            print("hello", 42, true)
            warn("careful")
            print({1, 2})
            return nil
        "#,
        )
        .unwrap();
    let logs = engine.logs();
    assert_eq!(logs.len(), 3);
    assert_eq!(logs[0], "hello\t42\ttrue");
    assert!(logs[1].contains("careful"));
    assert!(logs[1].starts_with("WARN: "));
    engine.clear_logs();
    assert!(engine.logs().is_empty());
}

#[test]
fn execute_return_values_and_eval_helpers() {
    let (engine, _scene) = engine_with_services();
    assert_eq!(engine.eval_number("return 1 + 2 * 3").unwrap(), 7.0);
    assert_eq!(engine.eval_string("return 'hi' .. '!'").unwrap(), "hi!");
    assert_eq!(engine.execute("return nil").unwrap(), ScriptValue::Nil);
    assert_eq!(engine.execute("local x = 5").unwrap(), ScriptValue::Nil);
    assert_eq!(
        engine.execute("return {1, 2, 3}").unwrap(),
        ScriptValue::Array(vec![
            ScriptValue::Number(1.0),
            ScriptValue::Number(2.0),
            ScriptValue::Number(3.0),
        ])
    );
    match engine.execute("return { a = 1, b = { 2, 3 } }").unwrap() {
        ScriptValue::Map(map) => {
            assert_eq!(map.get("a"), Some(&ScriptValue::Number(1.0)));
            assert_eq!(
                map.get("b"),
                Some(&ScriptValue::Array(vec![
                    ScriptValue::Number(2.0),
                    ScriptValue::Number(3.0),
                ]))
            );
        }
        other => panic!("expected map, got {other:?}"),
    }
    match engine.execute("return Vector3.new(1, 2, 3)").unwrap() {
        ScriptValue::Vector3(v) => assert_eq!(v, [1.0, 2.0, 3.0]),
        other => panic!("expected Vector3, got {other:?}"),
    }
    let p = engine
        .execute("local p = Instance.new('Part', workspace); p.Name = 'Ret'; return p")
        .unwrap();
    let id = match p {
        ScriptValue::Instance(id) => id,
        other => panic!("expected Instance, got {other:?}"),
    };
    assert_eq!(
        engine.scene().borrow().get(id).map(|i| i.name.clone()),
        Some("Ret".to_string())
    );
    assert!(engine.eval_number("return 'not a number'").is_err());
    assert!(engine.eval_string("return 5").is_err());
}

#[test]
fn script_global_bound_in_run_script_in_instance() {
    let (engine, scene) = engine_with_services();
    let script_id = {
        let mut s = scene.borrow_mut();
        let root = s.root;
        let folder_id = s.create("Folder", "Scripts", Some(root));
        let id = s.create("Script", "Runner", Some(folder_id));
        s.set_property(
            id,
            "Source",
            RbxValue::String(
                r#"
                assert(script ~= nil)
                assert(script.Name == "Runner")
                assert(script.ClassName == "Script")
                assert(script.Parent ~= nil)
                assert(script.Parent.Name == "Scripts")
                local p = Instance.new("Part", workspace)
                p.Name = "FromScript"
                print("running", script:GetFullName())
                return script.Parent.Name .. "/" .. p.Name
            "#
                .to_string(),
            ),
        );
        id
    };
    let result = engine.run_script_in_instance(script_id).unwrap();
    match result {
        ScriptValue::String(s) => {
            assert!(s.ends_with("Scripts/FromScript"), "unexpected result {s}");
        }
        other => panic!("unexpected result {other:?}"),
    }
    let logs = engine.logs();
    assert!(logs.iter().any(|l| l.starts_with("running\t") && l.contains("Runner")));

    // `script` is cleared again for plain execute calls unless a script is running.
    let result = engine.execute("return script").unwrap();
    assert_eq!(result, ScriptValue::Nil);

    // Script with no Source property yields nil.
    let empty_id = {
        let mut s = scene.borrow_mut();
        let root = s.root;
        let id = s.create("Script", "Empty", Some(root));
        s.set_property(id, "Source", RbxValue::String(String::new()));
        id
    };
    assert_eq!(engine.run_script_in_instance(empty_id).unwrap(), ScriptValue::Nil);

    // Missing instance errors.
    assert!(engine.run_script_in_instance(999_999).is_err());
}

#[test]
fn errors_carry_line_information() {
    let (engine, _scene) = engine_with_services();
    let err = engine.execute("local a = 1\nlocal b = 2\nerror('boom on line 3')\nreturn 5").unwrap_err();
    assert!(err.message.contains("boom on line 3"), "message: {}", err.message);
    assert_eq!(err.line, Some(3), "message: {}", err.message);
    assert!(err.to_string().contains("boom on line 3"));

    let err = engine.execute("return not valid lua @@@").unwrap_err();
    assert!(err.line.is_some());
    let err = engine.execute("local x = nil; return x.y").unwrap_err();
    assert!(err.message.contains("nil"), "message: {}", err.message);
}

#[test]
fn sandbox_blocks_dangerous_globals() {
    let (engine, _scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        assert(io == nil)
        assert(dofile == nil)
        assert(loadfile == nil)
        assert(loadstring == nil)
        assert(package == nil)
        assert(os.execute == nil)
        assert(os.remove == nil)
        assert(os.rename == nil)
        assert(os.exit == nil)
        assert(os.getenv == nil)
        -- safe os functions remain available
        assert(type(os.clock) == "function")
        assert(type(os.time) == "function")
        assert(type(require) == "function")
        local ok = pcall(function() require("some-module") end)
        assert(not ok, "require must fail in the sandbox")
        return true
    "#,
    );
    assert!(ok);
}

#[test]
fn game_services_and_global_aliases() {
    let (engine, scene) = engine_with_services();
    let ok = run_bool(
        &engine,
        r#"
        local ws = workspace
        assert(game:GetService("Workspace") == ws)
        assert(game.Workspace == ws)
        assert(game:FindFirstChild("Workspace") == ws)
        local players = game:GetService("Players")
        assert(game:GetService("Players") == players)
        assert(players.ClassName == "Players")
        assert(players:IsA("Instance"))
        local custom = game:GetService("TweenService")
        assert(custom == game:GetService("TweenService"))
        assert(typeof(game) == "Instance")
        return true
    "#,
    );
    assert!(ok);
    let s = scene.borrow();
    let ws = s.get_service("Workspace").unwrap();
    assert_eq!(s.get(ws).unwrap().class_name, "Workspace");
    assert!(s.get_service("TweenService").is_some());
}

#[test]
fn instance_from_existing_and_scene_interop() {
    let (engine, scene) = engine_with_services();
    let id = {
        let mut s = scene.borrow_mut();
        let ws = s.get_service("Workspace").unwrap();
        let id = s.create("Part", "MadeInRust", Some(ws));
        s.set_property(id, "Position", RbxValue::Vector3([1.0, 2.0, 3.0]));
        id
    };
    let ok = run_bool(
        &engine,
        &format!(
            r#"
            local p = Instance.fromExisting({id})
            assert(p.Name == "MadeInRust")
            assert(p.Position == Vector3.new(1, 2, 3))
            assert(workspace:FindFirstChild("MadeInRust") == p)
            p.Size = Vector3.new(4, 5, 6)
            return p.Size == Vector3.new(4, 5, 6)
        "#
        ),
    );
    assert!(ok);
    assert_eq!(
        scene.borrow().get_property(id, "Size"),
        Some(&RbxValue::Vector3([4.0, 5.0, 6.0]))
    );

    assert!(engine.execute("return Instance.fromExisting(424242424)").is_err());
}

#[test]
fn reentrant_scene_access_from_callbacks() {
    let (engine, _scene) = engine_with_services();
    // A Changed handler that reads/writes the Scene re-entrantly must not panic.
    let ok = run_bool(
        &engine,
        r#"
        local p = Instance.new("Part", workspace)
        local hits = 0
        p.Changed:Connect(function(prop)
            if prop == "Position" and p.Size.X == 4 then
                hits = hits + 1
                p.Anchored = true
                local other = Instance.new("Part", workspace)
                other.Name = "Nested_Change"
            end
        end)
        p.Position = Vector3.new(5, 5, 5)
        assert(p.Anchored == true)
        assert(workspace:FindFirstChild("Nested_Change") ~= nil)
        return hits == 1
    "#,
    );
    assert!(ok);
}
