#![cfg_attr(not(test), warn(missing_docs, missing_debug_implementations))]
/*!
    Roblox datatypes, instances and reflection for Lune.
*/

#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the crate is published as part of the workspace, not on its own"
)]

#[cfg(feature = "mlua")]
use mlua::prelude::*;

#[cfg(feature = "mlua")]
use lune_utils::TableBuilder;

/// Implementations of the Roblox datatypes and their Lua conversions.
pub mod datatypes;
/// Reading and writing Roblox file formats.
pub mod document;
/// The Instance hierarchy and its properties.
pub mod instance;
/// The embedded Roblox reflection database.
pub mod reflection;

#[cfg(feature = "mlua")]
pub(crate) mod exports;
pub(crate) mod shared;

#[cfg(feature = "mlua")]
use exports::export;

#[cfg(feature = "mlua")]
fn create_all_exports(lua: Lua) -> LuaResult<Vec<(&'static str, LuaValue)>> {
    use datatypes::types::*;
    use instance::Instance;
    Ok(vec![
        // Datatypes
        export::<Axes>(lua.clone())?,
        export::<BrickColor>(lua.clone())?,
        export::<CFrame>(lua.clone())?,
        export::<Color3>(lua.clone())?,
        export::<ColorSequence>(lua.clone())?,
        export::<ColorSequenceKeypoint>(lua.clone())?,
        export::<Content>(lua.clone())?,
        export::<Faces>(lua.clone())?,
        export::<Font>(lua.clone())?,
        export::<NumberRange>(lua.clone())?,
        export::<NumberSequence>(lua.clone())?,
        export::<NumberSequenceKeypoint>(lua.clone())?,
        export::<PhysicalProperties>(lua.clone())?,
        export::<Random>(lua.clone())?,
        export::<Ray>(lua.clone())?,
        export::<Rect>(lua.clone())?,
        export::<UDim>(lua.clone())?,
        export::<UDim2>(lua.clone())?,
        export::<UniqueId>(lua.clone())?,
        export::<Region3>(lua.clone())?,
        export::<Region3int16>(lua.clone())?,
        export::<Vector2>(lua.clone())?,
        export::<Vector2int16>(lua.clone())?,
        export::<Vector3>(lua.clone())?,
        export::<Vector3int16>(lua.clone())?,
        // Classes
        export::<Instance>(lua.clone())?,
        // Singletons
        ("Enum", enums_to_lua(&lua)?),
    ])
}

/**
    Creates a table containing all the Roblox datatypes, classes, and singletons.

    Note that this is not guaranteed to contain any value unless indexed directly,
    it may be optimized to use lazy initialization in the future.

    # Errors

    Errors when out of memory or when a value cannot be created.
*/
#[cfg(feature = "mlua")]
pub fn module(lua: Lua) -> LuaResult<LuaTable> {
    // FUTURE: We can probably create these lazily as users
    // index the main exports (this return value) table and
    // save some memory and startup time. The full exports
    // table is quite big and probably won't get any smaller
    // since we impl all roblox constructors for each datatype.
    let exports = create_all_exports(lua.clone())?;
    TableBuilder::new(lua)?
        .with_values(exports)?
        .build_readonly()
}

/**
    Gives the `Enum` singleton, the same userdata that [`module`] exports as `Enum`.

    Every call for the same Lua state gives the same userdata, so an enum or an item
    reached through it is `rawequal` to the one reached through the module.

    # Errors

    Errors when out of memory.
*/
#[cfg(feature = "mlua")]
pub fn enums(lua: &Lua) -> LuaResult<LuaValue> {
    datatypes::types::enums_to_lua(lua)
}
