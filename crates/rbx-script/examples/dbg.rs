use rbx_core::Scene;
use rbx_script::ScriptEngine;
fn main() {
    let (engine, _scene) = ScriptEngine::from_scene(Scene::with_services()).unwrap();
    let r = engine.run(r#"
        local p = Instance.new("Part", workspace)
        print("size", tostring(p.Size), tostring(p.Size.X), tostring(p.Anchored))
        local hits = 0
        p.Changed:Connect(function(prop)
            print("changed", prop, "hits", hits, "sizeX", tostring(p.Size.X), tostring(p.Anchored))
            if prop == "Position" and p.Size.X == 4 then
                hits = hits + 1
                p.Anchored = true
                print("setting anchored", tostring(p.Anchored))
                local other = Instance.new("Part", workspace)
                other.Name = "Nested_Change"
            end
        end)
        p.Position = Vector3.new(5, 5, 5)
        print("after", tostring(p.Anchored), hits)
        return hits
    "#);
    println!("RESULT = {:?}", r);
    println!("LOGS = {:#?}", engine.logs());
}
