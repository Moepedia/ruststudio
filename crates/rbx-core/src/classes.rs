//! Roblox class hierarchy.  Small hand-written table covering the classes the
//! editor/script/render crates round-trip; unknown classes fall back to
//! `Instance`.

/// Returns the direct superclass of a class name, or `None` if unknown.
pub fn class_parent(class_name: &str) -> Option<&'static str> {
    let parent = match class_name {
        // Root
        "Instance" => return None,

        // DataModel is represented by the scene root itself.
        "DataModel" => "Instance",

        // Base / abstract classes
        "PVInstance" => "Instance",
        "BasePart" => "PVInstance",
        "FormFactorPart" => "BasePart",
        "Part" => "FormFactorPart",
        "WedgePart" => "FormFactorPart",
        "CornerWedgePart" => "FormFactorPart",
        "TrussPart" => "BasePart",
        "MeshPart" => "BasePart",
        "SpawnLocation" => "Part",
        "Seat" => "Part",
        "VehicleSeat" => "BasePart",
        "SkateboardPlatform" => "BasePart",
        "Model" => "PVInstance",
        "WorldModel" => "Model",
        "Folder" => "Instance",
        "Configuration" => "Instance",
        "Tool" => "BackpackItem",
        "BackpackItem" => "Instance",
        "HopperBin" => "BackpackItem",

        // Containers
        "LuaSourceContainer" => "Instance",
        "BaseScript" => "LuaSourceContainer",
        "Script" => "BaseScript",
        "LocalScript" => "BaseScript",
        "ModuleScript" => "LuaSourceContainer",
        "CoreScript" => "BaseScript",

        // GUI
        "GuiBase" => "Instance",
        "GuiBase2d" => "GuiBase",
        "GuiObject" => "GuiBase2d",
        "Frame" => "GuiObject",
        "ScrollingFrame" => "GuiObject",
        "TextLabel" => "GuiObject",
        "ImageLabel" => "GuiObject",
        "TextBox" => "GuiObject",
        "ViewportFrame" => "GuiObject",
        "VideoFrame" => "GuiObject",
        "GuiButton" => "GuiObject",
        "TextButton" => "GuiButton",
        "ImageButton" => "GuiButton",
        "LayerCollector" => "GuiBase2d",
        "ScreenGui" => "LayerCollector",
        "BillboardGui" => "LayerCollector",
        "SurfaceGui" => "LayerCollector",
        "GuiBase3d" => "GuiBase",
        "SurfaceGuiBase" => "GuiBase",
        "SelectionBox" => "Instance",
        "SelectionPartLasso" => "Instance",
        "Highlight" => "Instance",

        // Lighting
        "Light" => "Instance",
        "PointLight" => "Light",
        "SpotLight" => "Light",
        "SurfaceLight" => "Light",
        "Atmosphere" => "Instance",
        "Sky" => "Instance",
        "Clouds" => "Instance",
        "BloomEffect" => "PostEffect",
        "BlurEffect" => "PostEffect",
        "SunRaysEffect" => "PostEffect",
        "ColorCorrectionEffect" => "PostEffect",
        "DepthOfFieldEffect" => "PostEffect",
        "PostEffect" => "Instance",

        // Misc gameplay
        "Camera" => "Instance",
        "Humanoid" => "Instance",
        "HumanoidDescription" => "Instance",
        "Sound" => "Instance",
        "SoundGroup" => "Instance",
        "Decal" => "FaceInstance",
        "Texture" => "Decal",
        "FaceInstance" => "Instance",
        "Attachment" => "Instance",
        "Bone" => "Attachment",
        "JointInstance" => "Instance",
        "Weld" => "JointInstance",
        "WeldConstraint" => "Instance",
        "Motor6D" => "JointInstance",
        "Snap" => "JointInstance",
        "Glue" => "JointInstance",
        "HingeConstraint" => "Instance",
        "BallSocketConstraint" => "Instance",
        "RopeConstraint" => "Instance",
        "RodConstraint" => "Instance",
        "SpringConstraint" => "Instance",
        "ParticleEmitter" => "Instance",
        "Fire" => "Instance",
        "Smoke" => "Instance",
        "Sparkles" => "Instance",
        "Explosion" => "Instance",
        "ForceField" => "Instance",
        "Terrain" => "Instance",
        "Spawner" => "Instance",
        "Team" => "Instance",
        "Player" => "Instance",
        "Players" => "Instance",
        "ValueBase" => "Instance",
        "StringValue" => "ValueBase",
        "NumberValue" => "ValueBase",
        "IntValue" => "ValueBase",
        "BoolValue" => "ValueBase",
        "ObjectValue" => "ValueBase",
        "CFrameValue" => "ValueBase",
        "Vector3Value" => "ValueBase",
        "Color3Value" => "ValueBase",
        "BrickColorValue" => "ValueBase",
        "RayValue" => "ValueBase",

        // Services
        "Workspace" => "Model",
        "Lighting" => "Instance",
        "ReplicatedStorage" => "Instance",
        "ReplicatedFirst" => "Instance",
        "ServerScriptService" => "Instance",
        "ServerStorage" => "Instance",
        "StarterGui" => "Instance",
        "StarterPack" => "Instance",
        "StarterPlayer" => "Instance",
        "StarterPlayerScripts" => "Instance",
        "StarterCharacterScripts" => "Instance",
        "SoundService" => "Instance",
        "Teams" => "Instance",
        "Chat" => "Instance",
        "LocalizationService" => "Instance",
        "MaterialService" => "Instance",
        "TestService" => "Instance",
        "TextChatService" => "Instance",
        "CollectionService" => "Instance",
        "Debris" => "Instance",
        "RunService" => "Instance",
        "UserInputService" => "Instance",
        "ContextActionService" => "Instance",
        "TweenService" => "Instance",
        "HttpService" => "Instance",
        "DataStoreService" => "Instance",

        _ => return None,
    };
    Some(parent)
}

/// True if `class_name` is `ancestor` or derives from it (case-sensitive).
pub fn is_a_class(class_name: &str, ancestor: &str) -> bool {
    if class_name == ancestor {
        return true;
    }
    let mut cur = class_name;
    let mut steps = 0;
    while let Some(parent) = class_parent(cur) {
        if parent == ancestor {
            return true;
        }
        cur = parent;
        steps += 1;
        if steps > 64 {
            break;
        }
    }
    false
}

/// True if `instance` is or derives from `class_name`.
pub fn is_a(instance: &crate::Instance, class_name: &str) -> bool {
    is_a_class(&instance.class_name, class_name)
}
