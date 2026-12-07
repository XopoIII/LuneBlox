use mlua::prelude::*;

pub(crate) fn create(lua: Lua) -> LuaResult<LuaValue> {
    lua.create_table()?.into_lua(&lua)
}
