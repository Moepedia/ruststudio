//! CollectionService: instance tagging system.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use mlua::{Lua, Table, UserData, UserDataMethods, Value as LuaValue};
use rbx_core::InstanceId;

use crate::instance::InstanceUd;
use crate::state::StateRef;

fn rt(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

// ============================================================================
// Collection tracking (instance -> tags, tag -> instances)
// ============================================================================

pub type TagRegistry = Rc<RefCell<HashMap<String, HashSet<InstanceId>>>>;

pub fn create_tag_registry() -> TagRegistry {
    Rc::new(RefCell::new(HashMap::new()))
}

#[derive(Clone)]
pub struct CollectionServiceUd {
    pub state: StateRef,
    pub tags: TagRegistry,
}

impl UserData for CollectionServiceUd {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("AddTag", |_lua, this: &Self, (instance_ud, tag): (mlua::AnyUserData, String)| {
            let instance = instance_ud
                .borrow::<InstanceUd>()
                .map_err(|_| rt("AddTag expects an Instance"))?;

            let mut registry = this.tags.borrow_mut();
            registry.entry(tag).or_insert_with(HashSet::new).insert(instance.id);
            Ok(())
        });

        methods.add_method("RemoveTag", |_lua, this: &Self, (instance_ud, tag): (mlua::AnyUserData, String)| {
            let instance = instance_ud
                .borrow::<InstanceUd>()
                .map_err(|_| rt("RemoveTag expects an Instance"))?;

            let mut registry = this.tags.borrow_mut();
            if let Some(instances) = registry.get_mut(&tag) {
                instances.remove(&instance.id);
                if instances.is_empty() {
                    registry.remove(&tag);
                }
            }
            Ok(())
        });

        methods.add_method("HasTag", |_lua, this: &Self, (instance_ud, tag): (mlua::AnyUserData, String)| {
            let instance = instance_ud
                .borrow::<InstanceUd>()
                .map_err(|_| rt("HasTag expects an Instance"))?;

            let registry = this.tags.borrow();
            Ok(registry
                .get(&tag)
                .map(|instances| instances.contains(&instance.id))
                .unwrap_or(false))
        });

        methods.add_method("GetTagged", |lua, this: &Self, tag: String| {
            let instance_ids = {
                let registry = this.tags.borrow();
                registry
                    .get(&tag)
                    .cloned()
                    .unwrap_or_default()
            };

            let table = lua.create_table()?;
            for (i, id) in instance_ids.iter().enumerate() {
                table.raw_set(
                    i + 1,
                    lua.create_userdata(InstanceUd {
                        state: this.state.clone(),
                        id: *id,
                    })?,
                )?;
            }
            Ok(table)
        });

        methods.add_method("GetTags", |lua, this: &Self, instance_ud: mlua::AnyUserData| {
            let instance = instance_ud
                .borrow::<InstanceUd>()
                .map_err(|_| rt("GetTags expects an Instance"))?;

            let tags = {
                let registry = this.tags.borrow();
                registry
                    .iter()
                    .filter(|(_, instances)| instances.contains(&instance.id))
                    .map(|(tag, _)| tag.clone())
                    .collect::<Vec<_>>()
            };

            let table = lua.create_table()?;
            for (i, tag) in tags.into_iter().enumerate() {
                table.raw_set(i + 1, lua.create_string(&tag)?)?;
            }
            Ok(table)
        });
    }
}

pub fn register_collection_service(lua: &Lua, state: &StateRef, tags: TagRegistry) -> mlua::Result<()> {
    let service = lua.create_userdata(CollectionServiceUd {
        state: state.clone(),
        tags,
    })?;

    // Store in globals or inject into game:GetService
    let globals = lua.globals();
    if let Ok(game) = globals.get::<Table>("game") {
        // Would inject via GetService metatable, but for now simple injection:
        globals.set("CollectionService", service)?;
    }

    Ok(())
}
