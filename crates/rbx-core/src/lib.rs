//! Core scene model for RustStudio: instances, typed values, datatypes and
//! class hierarchy helpers.
//!
//! The public API in this crate is the shared contract between the formats,
//! scripting, render and editor crates.  It intentionally keeps the core model
//! small and dependency-light.

pub mod classes;
pub mod datatypes;
pub mod defaults;
pub mod scene;
pub mod value;

pub use classes::{class_parent, is_a, is_a_class};
pub use datatypes::{
    cframe_from_value, cframe_to_value, color3_from_value, color3_to_value, udim2_from_value,
    udim2_to_value, vector2_from_value, vector3_from_value, vector3_to_value, BrickColor, CFrame,
    Color3, UDim, UDim2, Vector2, Vector3,
};
pub use defaults::default_properties;
pub use scene::{Instance, Scene};
pub use value::Value;

pub type InstanceId = u64;
