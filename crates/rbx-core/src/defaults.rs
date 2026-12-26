//! Default property presets for common Roblox classes.

use std::collections::BTreeMap;

use crate::datatypes::{cframe_to_value, udim2_to_value, BrickColor, CFrame, UDim2, Vector3};
use crate::value::Value;

fn vec3(x: f32, y: f32, z: f32) -> Value {
    Value::Vector3([x, y, z])
}

fn vec2(x: f32, y: f32) -> Value {
    Value::Vector2([x, y])
}

fn color(c: [f32; 3]) -> Value {
    Value::Color3(c)
}

/// Insert base part defaults into `props` (used for Part and its subclasses).
fn part_defaults(props: &mut BTreeMap<String, Value>) {
    let grey = BrickColor::Grey.to_color3().to_array();
    props.insert("Size".into(), vec3(4.0, 1.0, 2.0));
    props.insert("CFrame".into(), cframe_to_value(CFrame::identity()));
    props.insert("Position".into(), vec3(0.0, 0.0, 0.0));
    props.insert("Anchored".into(), Value::Bool(false));
    props.insert("CanCollide".into(), Value::Bool(true));
    props.insert("CanTouch".into(), Value::Bool(true));
    props.insert("CanQuery".into(), Value::Bool(true));
    props.insert("CastShadow".into(), Value::Bool(true));
    props.insert("Color".into(), color(grey));
    props.insert("BrickColor".into(), Value::Number(BrickColor::Grey.number() as f64));
    props.insert("Material".into(), Value::Number(256.0));
    props.insert("Transparency".into(), Value::Number(0.0));
    props.insert("Reflectance".into(), Value::Number(0.0));
    props.insert("Massless".into(), Value::Bool(false));
    props.insert("TopSurface".into(), Value::Number(0.0));
    props.insert("BottomSurface".into(), Value::Number(0.0));
    props.insert("LeftSurface".into(), Value::Number(0.0));
    props.insert("RightSurface".into(), Value::Number(0.0));
    props.insert("FrontSurface".into(), Value::Number(0.0));
    props.insert("BackSurface".into(), Value::Number(0.0));
}

fn gui_object_defaults(props: &mut BTreeMap<String, Value>) {
    props.insert("Position".into(), udim2_to_value(UDim2::new(0.0, 0, 0.0, 0)));
    props.insert("Size".into(), udim2_to_value(UDim2::new(0.0, 100, 0.0, 100)));
    props.insert("AnchorPoint".into(), vec2(0.0, 0.0));
    props.insert("Visible".into(), Value::Bool(true));
    props.insert("BackgroundColor3".into(), color([0.639, 0.635, 0.647]));
    props.insert("BackgroundTransparency".into(), Value::Number(0.0));
    props.insert("BorderSizePixel".into(), Value::Number(1.0));
    props.insert("Rotation".into(), Value::Number(0.0));
    props.insert("ZIndex".into(), Value::Number(1.0));
    props.insert("ClipsDescendants".into(), Value::Bool(false));
    props.insert("LayoutOrder".into(), Value::Number(0.0));
}

/// Default properties for `class_name`.  Unknown classes get an empty map.
pub fn default_properties(class_name: &str) -> BTreeMap<String, Value> {
    let mut props = BTreeMap::new();
    match class_name {
        "Part" | "SpawnLocation" | "Seat" | "VehicleSeat" | "MeshPart" | "WedgePart"
        | "CornerWedgePart" | "TrussPart" | "SkateboardPlatform" => {
            part_defaults(&mut props);
            match class_name {
                "SpawnLocation" => {
                    props.insert("Neutral".into(), Value::Bool(true));
                    props.insert("Duration".into(), Value::Number(0.0));
                    props.insert("Enabled".into(), Value::Bool(true));
                }
                "Seat" | "VehicleSeat" => {
                    props.insert("Disabled".into(), Value::Bool(false));
                }
                "MeshPart" => {
                    props.insert("MeshId".into(), Value::String(String::new()));
                    props.insert("TextureID".into(), Value::String(String::new()));
                    props.insert("DoubleSided".into(), Value::Bool(false));
                }
                _ => {}
            }
        }
        "Model" | "WorldModel" | "Workspace" => {
            props.insert("PrimaryPart".into(), Value::Nil);
            if class_name == "WorldModel" {
                props.insert("LevelOfDetail".into(), Value::String("Automatic".into()));
            }
            if class_name == "Workspace" {
                props.insert("Gravity".into(), Value::Number(196.2));
                props.insert("FallenPartsDestroyHeight".into(), Value::Number(-500.0));
                props.insert("StreamingEnabled".into(), Value::Bool(false));
            }
        }
        "Folder" | "Configuration" => {}
        "Script" | "LocalScript" => {
            props.insert("Source".into(), Value::String(String::new()));
            props.insert("Disabled".into(), Value::Bool(false));
            props.insert("RunContext".into(), Value::String("Legacy".into()));
        }
        "ModuleScript" => {
            props.insert("Source".into(), Value::String(String::new()));
        }
        "Camera" => {
            props.insert("CFrame".into(), cframe_to_value(CFrame::new(Vector3::new(0.0, 20.0, 20.0))));
            props.insert("FieldOfView".into(), Value::Number(70.0));
            props.insert("Focus".into(), cframe_to_value(CFrame::identity()));
            props.insert("CameraType".into(), Value::String("Fixed".into()));
            props.insert("CameraSubject".into(), Value::Nil);
        }
        "Humanoid" => {
            props.insert("Health".into(), Value::Number(100.0));
            props.insert("MaxHealth".into(), Value::Number(100.0));
            props.insert("WalkSpeed".into(), Value::Number(16.0));
            props.insert("JumpPower".into(), Value::Number(50.0));
            props.insert("JumpHeight".into(), Value::Number(7.2));
            props.insert("HipHeight".into(), Value::Number(2.0));
            props.insert("AutoRotate".into(), Value::Bool(true));
            props.insert("DisplayName".into(), Value::String(String::new()));
        }
        "Decal" | "Texture" => {
            props.insert("Texture".into(), Value::String(String::new()));
            props.insert("Transparency".into(), Value::Number(0.0));
            props.insert("ZIndex".into(), Value::Number(1.0));
            props.insert("Face".into(), Value::Number(5.0));
            if class_name == "Texture" {
                props.insert("StudsPerTileU".into(), Value::Number(2.0));
                props.insert("StudsPerTileV".into(), Value::Number(2.0));
            }
        }
        "SurfaceGui" | "ScreenGui" | "BillboardGui" => {
            props.insert("Enabled".into(), Value::Bool(true));
            if class_name == "SurfaceGui" {
                props.insert("Face".into(), Value::Number(5.0));
                props.insert("CanvasSize".into(), vec2(800.0, 600.0));
                props.insert("Adornee".into(), Value::Nil);
                props.insert("AlwaysOnTop".into(), Value::Bool(false));
                props.insert("ClipsDescendants".into(), Value::Bool(false));
                props.insert("LightInfluence".into(), Value::Number(0.0));
                props.insert("PixelsPerStud".into(), Value::Number(50.0));
                props.insert("ZIndexBehavior".into(), Value::String("Sibling".into()));
            } else if class_name == "ScreenGui" {
                props.insert("IgnoreGuiInset".into(), Value::Bool(false));
                props.insert("ResetOnSpawn".into(), Value::Bool(true));
                props.insert("DisplayOrder".into(), Value::Number(0.0));
                props.insert("ZIndexBehavior".into(), Value::String("Sibling".into()));
            } else {
                props.insert("Size".into(), udim2_to_value(UDim2::new(0.0, 0, 0.0, 0)));
                props.insert("StudsOffset".into(), vec3(0.0, 0.0, 0.0));
                props.insert("Adornee".into(), Value::Nil);
                props.insert("AlwaysOnTop".into(), Value::Bool(false));
            }
        }
        "TextLabel" | "TextButton" | "TextBox" => {
            gui_object_defaults(&mut props);
            props.insert("Text".into(), Value::String(class_name.to_string()));
            props.insert("TextSize".into(), Value::Number(14.0));
            props.insert("TextColor3".into(), color([0.105, 0.165, 0.173]));
            props.insert("TextTransparency".into(), Value::Number(0.0));
            props.insert("TextScaled".into(), Value::Bool(false));
            props.insert("TextWrapped".into(), Value::Bool(false));
            props.insert("TextXAlignment".into(), Value::String("Center".into()));
            props.insert("TextYAlignment".into(), Value::String("Center".into()));
            props.insert("Font".into(), Value::String("SourceSans".into()));
            props.insert("FontFace".into(), Value::Map(BTreeMap::new()));
            if class_name == "TextBox" {
                props.insert("PlaceholderText".into(), Value::String(String::new()));
                props.insert("ClearTextOnFocus".into(), Value::Bool(true));
            }
        }
        "Frame" | "ScrollingFrame" | "ImageLabel" | "ImageButton" | "ViewportFrame" => {
            gui_object_defaults(&mut props);
            if class_name == "ScrollingFrame" {
                props.insert("CanvasSize".into(), udim2_to_value(UDim2::new(0.0, 0, 2.0, 0)));
                props.insert("ScrollBarThickness".into(), Value::Number(12.0));
                props.insert("ScrollingEnabled".into(), Value::Bool(true));
            }
            if class_name == "ImageLabel" || class_name == "ImageButton" {
                props.insert("Image".into(), Value::String(String::new()));
                props.insert("ImageTransparency".into(), Value::Number(0.0));
                props.insert("ScaleType".into(), Value::String("Stretch".into()));
            }
        }
        "PointLight" | "SpotLight" | "SurfaceLight" => {
            props.insert("Brightness".into(), Value::Number(1.0));
            props.insert("Color".into(), color([1.0, 1.0, 1.0]));
            props.insert("Range".into(), Value::Number(8.0));
            props.insert("Enabled".into(), Value::Bool(true));
            props.insert("Shadows".into(), Value::Bool(false));
            if class_name != "PointLight" {
                props.insert("Angle".into(), Value::Number(90.0));
                props.insert("Face".into(), Value::Number(5.0));
            }
            if class_name == "SpotLight" {
                props.insert("Face".into(), Value::Number(5.0));
            }
        }
        "Sound" => {
            props.insert("SoundId".into(), Value::String(String::new()));
            props.insert("Volume".into(), Value::Number(0.5));
            props.insert("Looped".into(), Value::Bool(false));
            props.insert("Playing".into(), Value::Bool(false));
            props.insert("PlaybackSpeed".into(), Value::Number(1.0));
        }
        "Attachment" => {
            props.insert("CFrame".into(), cframe_to_value(CFrame::identity()));
            props.insert("Position".into(), vec3(0.0, 0.0, 0.0));
            props.insert("Visible".into(), Value::Bool(false));
        }
        "StringValue" => {
            props.insert("Value".into(), Value::String(String::new()));
        }
        "NumberValue" | "IntValue" => {
            props.insert("Value".into(), Value::Number(0.0));
        }
        "BoolValue" => {
            props.insert("Value".into(), Value::Bool(false));
        }
        "ObjectValue" => {
            props.insert("Value".into(), Value::Nil);
        }
        "Team" => {
            props.insert("TeamColor".into(), Value::Color3(BrickColor::White.to_color3().to_array()));
            props.insert("AutoAssignable".into(), Value::Bool(true));
        }
        "Lighting" => {
            props.insert("Ambient".into(), color([0.0, 0.0, 0.0]));
            props.insert("OutdoorAmbient".into(), color([0.502, 0.502, 0.502]));
            props.insert("Brightness".into(), Value::Number(2.0));
            props.insert("ClockTime".into(), Value::Number(14.0));
            props.insert("GeographicLatitude".into(), Value::Number(0.0));
            props.insert("GlobalShadows".into(), Value::Bool(true));
            props.insert("FogEnd".into(), Value::Number(100000.0));
            props.insert("FogStart".into(), Value::Number(0.0));
            props.insert("FogColor".into(), color([0.753, 0.753, 0.753]));
            props.insert("EnvironmentDiffuseScale".into(), Value::Number(1.0));
            props.insert("EnvironmentSpecularScale".into(), Value::Number(1.0));
        }
        "Players" => {
            props.insert("CharacterAutoLoads".into(), Value::Bool(true));
            props.insert("RespawnTime".into(), Value::Number(5.0));
        }
        "Terrain" => {
            props.insert("WaterColor".into(), color([0.16, 0.34, 0.53]));
            props.insert("WaterTransparency".into(), Value::Number(0.2));
        }
        "ParticleEmitter" => {
            props.insert("Enabled".into(), Value::Bool(true));
            props.insert("Rate".into(), Value::Number(20.0));
            props.insert("Lifetime".into(), Value::Number(1.0));
            props.insert("Speed".into(), Value::Number(5.0));
            props.insert("Color".into(), color([1.0, 1.0, 1.0]));
            props.insert("Size".into(), Value::Number(1.0));
            props.insert("Transparency".into(), Value::Number(0.0));
        }
        _ => {}
    }
    props
}
