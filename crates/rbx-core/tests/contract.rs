#[cfg(test)]
mod tests {
    use rbx_core::*;

    #[test]
    fn test_contract_compiles_and_runs() {
        let mut scene = Scene::with_services();

        let ws = scene.get_service("Workspace").expect("Workspace exists");
        assert_eq!(scene.full_name(ws), "Workspace");
        assert_eq!(scene.get_path(ws), "/Workspace");

        let p1 = scene.create("Part", "Baseplate", Some(ws));
        assert_eq!(scene.full_name(p1), "Workspace/Baseplate");
        assert_eq!(scene.get_path(p1), "/Workspace/Baseplate");

        let script = scene.create("Script", "MainScript", Some(p1));
        assert_eq!(
            scene.full_name(script),
            "Workspace/Baseplate/MainScript"
        );

        let inst = scene.get(p1).unwrap();
        assert_eq!(inst.name, "Baseplate");
        assert_eq!(inst.class_name, "Part");

        scene.set_property(p1, "Name", Value::String("Ground".into()));
        assert_eq!(scene.get(p1).unwrap().name, "Ground");
        assert_eq!(scene.full_name(script), "Workspace/Ground/MainScript");

        assert_eq!(scene.find_child(ws, "Ground"), Some(p1));
        assert_eq!(scene.find_first_child_of_class(ws, "Part"), Some(p1));

        // Descendants
        let des = scene.descendants(ws);
        assert!(des.contains(&p1));
        assert!(des.contains(&script));

        // Cycles prevention
        assert!(!scene.set_parent(ws, Some(script)));
        assert!(!scene.set_parent(p1, Some(p1)));

        // Removal
        assert!(scene.remove(p1));
        assert!(scene.get(p1).is_none());
        assert!(scene.get(script).is_none());
    }

    #[test]
    fn test_datatypes() {
        let v3 = Vector3::new(1.0, 2.0, 3.0);
        let val = vector3_to_value(v3);
        assert_eq!(vector3_from_value(&val), Some(v3));

        let cf = CFrame::from_rotation(v3, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        let val2 = cframe_to_value(cf);
        let cf2 = cframe_from_value(&val2).unwrap();
        assert_eq!(cf.position, cf2.position);

        let u2 = UDim2::new(0.5, 10, 1.0, -5);
        let val3 = udim2_to_value(u2);
        assert_eq!(udim2_from_value(&val3), Some(u2));

        let c = Color3::from_rgb8(255, 128, 0);
        let val4 = color3_to_value(c);
        let c2 = color3_from_value(&val4).unwrap();
        assert!((c.r - c2.r).abs() < 0.01);
    }

    #[test]
    fn test_class_hierarchy() {
        assert!(is_a_class("Part", "BasePart"));
        assert!(is_a_class("Part", "Instance"));
        assert!(is_a_class("SpawnLocation", "Part"));
        assert!(is_a_class("LocalScript", "LuaSourceContainer"));
        assert!(!is_a_class("Part", "Script"));
    }
}
