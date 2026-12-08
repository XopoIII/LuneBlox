use std::str::FromStr;

use mlua::prelude::*;

// The enum below has one variant per feature, so with none enabled it is empty
// and there is nothing to match on.
#[cfg(not(any(
    feature = "datetime",
    feature = "fs",
    feature = "luau",
    feature = "net",
    feature = "process",
    feature = "regex",
    feature = "roblox",
    feature = "serde",
    feature = "stdio",
    feature = "task",
)))]
compile_error!("lune-std requires at least one standard library feature");

/**
    A standard library provided by Lune.
*/
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
#[rustfmt::skip]
pub enum LuneStandardLibrary {
    /// The `datetime` library.
    /// The `datetime` library.
    #[cfg(feature = "datetime")] DateTime,
    /// The `fs` library.
    #[cfg(feature = "fs")]       Fs,
    /// The `luau` library.
    #[cfg(feature = "luau")]     Luau,
    /// The `net` library.
    #[cfg(feature = "net")]      Net,
    /// The `task` library.
    #[cfg(feature = "task")]     Task,
    /// The `process` library.
    #[cfg(feature = "process")]  Process,
    /// The `regex` library.
    #[cfg(feature = "regex")]    Regex,
    /// The `serde` library.
    #[cfg(feature = "serde")]    Serde,
    /// The `stdio` library.
    #[cfg(feature = "stdio")]    Stdio,
    /// The `roblox` library.
    #[cfg(feature = "roblox")]   Roblox,
}

impl LuneStandardLibrary {
    /**
        All available standard libraries.
    */
    #[rustfmt::skip]
    pub const ALL: &'static [Self] = &[
        #[cfg(feature = "datetime")] Self::DateTime,
        #[cfg(feature = "fs")]       Self::Fs,
        #[cfg(feature = "luau")]     Self::Luau,
        #[cfg(feature = "net")]      Self::Net,
        #[cfg(feature = "task")]     Self::Task,
        #[cfg(feature = "process")]  Self::Process,
        #[cfg(feature = "regex")]    Self::Regex,
        #[cfg(feature = "serde")]    Self::Serde,
        #[cfg(feature = "stdio")]    Self::Stdio,
        #[cfg(feature = "roblox")]   Self::Roblox,
    ];

    /**
        Gets the name of the library, such as `datetime` or `fs`.
    */
    #[must_use]
    #[rustfmt::skip]
    pub fn name(&self) -> &'static str {
        match *self {
            #[cfg(feature = "datetime")] Self::DateTime => "datetime",
            #[cfg(feature = "fs")]       Self::Fs       => "fs",
            #[cfg(feature = "luau")]     Self::Luau     => "luau",
            #[cfg(feature = "net")]      Self::Net      => "net",
            #[cfg(feature = "task")]     Self::Task     => "task",
            #[cfg(feature = "process")]  Self::Process  => "process",
            #[cfg(feature = "regex")]    Self::Regex    => "regex",
            #[cfg(feature = "serde")]    Self::Serde    => "serde",
            #[cfg(feature = "stdio")]    Self::Stdio    => "stdio",
            #[cfg(feature = "roblox")]   Self::Roblox   => "roblox",

        }
    }

    /**
        Returns type definitions for the library.
    */
    #[must_use]
    #[rustfmt::skip]
    pub fn typedefs(&self) -> String {
        match *self {
            #[cfg(feature = "datetime")] Self::DateTime => lune_std_datetime::typedefs(),
            #[cfg(feature = "fs")]       Self::Fs       => lune_std_fs::typedefs(),
            #[cfg(feature = "luau")]     Self::Luau     => lune_std_luau::typedefs(),
            #[cfg(feature = "net")]      Self::Net      => lune_std_net::typedefs(),
            #[cfg(feature = "task")]     Self::Task     => lune_std_task::typedefs(),
            #[cfg(feature = "process")]  Self::Process  => lune_std_process::typedefs(),
            #[cfg(feature = "regex")]    Self::Regex    => lune_std_regex::typedefs(),
            #[cfg(feature = "serde")]    Self::Serde    => lune_std_serde::typedefs(),
            #[cfg(feature = "stdio")]    Self::Stdio    => lune_std_stdio::typedefs(),
            #[cfg(feature = "roblox")]   Self::Roblox   => lune_std_roblox::typedefs(),

        }
    }

    /**
        Returns the type definition modules that [`typedefs`](Self::typedefs)
        requires from `@self`, as `(name, contents)` pairs.

        A library with submodules is written out as a directory module:
        `<library>/init.luau` holds its typedefs, and each submodule sits
        beside it as `<library>/<name>.luau`.
    */
    #[must_use]
    #[rustfmt::skip]
    pub fn typedef_submodules(&self) -> Vec<(&'static str, String)> {
        match self {
            #[cfg(feature = "datetime")] Self::DateTime => lune_std_datetime::typedef_submodules(),
            #[cfg(feature = "roblox")]   Self::Roblox   => lune_std_roblox::typedef_submodules(),

            _ => Vec::new(),
        }
    }

    /**
        Creates the Lua module for the library.

        # Errors

        If the library could not be created.
    */
    #[rustfmt::skip]
    pub fn module(&self, lua: Lua) -> LuaResult<LuaTable> {
        let mod_lua = lua.clone();
        let res: LuaResult<LuaTable> = match *self {
            #[cfg(feature = "datetime")] Self::DateTime => lune_std_datetime::module(mod_lua),
            #[cfg(feature = "fs")]       Self::Fs       => lune_std_fs::module(mod_lua),
            #[cfg(feature = "luau")]     Self::Luau     => lune_std_luau::module(mod_lua),
            #[cfg(feature = "net")]      Self::Net      => lune_std_net::module(mod_lua),
            #[cfg(feature = "task")]     Self::Task     => lune_std_task::module(mod_lua),
            #[cfg(feature = "process")]  Self::Process  => lune_std_process::module(mod_lua),
            #[cfg(feature = "regex")]    Self::Regex    => lune_std_regex::module(mod_lua),
            #[cfg(feature = "serde")]    Self::Serde    => lune_std_serde::module(mod_lua),
            #[cfg(feature = "stdio")]    Self::Stdio    => lune_std_stdio::module(mod_lua),
            #[cfg(feature = "roblox")]   Self::Roblox   => lune_std_roblox::module(mod_lua),

        };
        match res {
            Ok(v) => Ok(v),
            Err(e) => Err(e.context(format!(
                "Failed to create standard library '{}'",
                self.name()
            ))),
        }
    }
}

impl FromStr for LuneStandardLibrary {
    type Err = String;
    #[rustfmt::skip]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let low = s.trim().to_ascii_lowercase();
        Ok(match low.as_str() {
            #[cfg(feature = "datetime")] "datetime" => Self::DateTime,
            #[cfg(feature = "fs")]       "fs"       => Self::Fs,
            #[cfg(feature = "luau")]     "luau"     => Self::Luau,
            #[cfg(feature = "net")]      "net"      => Self::Net,
            #[cfg(feature = "task")]     "task"     => Self::Task,
            #[cfg(feature = "process")]  "process"  => Self::Process,
            #[cfg(feature = "regex")]    "regex"    => Self::Regex,
            #[cfg(feature = "serde")]    "serde"    => Self::Serde,
            #[cfg(feature = "stdio")]    "stdio"    => Self::Stdio,
            #[cfg(feature = "roblox")]   "roblox"   => Self::Roblox,

            _ => {
                return Err(format!(
                    "Unknown standard library '{low}'\nValid libraries are: {}",
                    Self::ALL
                        .iter()
                        .map(Self::name)
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            }
        })
    }
}
