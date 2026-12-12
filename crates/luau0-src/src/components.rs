/// One Luau library that the runtime compiles.
#[derive(Debug)]
pub(crate) struct ComponentSpec {
    /// Directory below `luau/`, and the name used in diagnostics.
    pub(crate) dir: &'static str,
    /// Static library name that the linker receives.
    pub(crate) lib: &'static str,
    /// Extra include directories, relative to `luau/`. `Common/include` is always added.
    pub(crate) includes: &'static [&'static str],
    /// Defines that belong to this library alone.
    pub(crate) defines: &'static [(&'static str, &'static str)],
    /// Only compiled when native code generation is enabled.
    pub(crate) codegen: bool,
}

/// Every component that `mlua-sys` needs, in the order it is compiled.
pub(crate) const COMPONENTS: &[ComponentSpec] = &[
    ComponentSpec {
        dir: "Common",
        lib: "luaucommon",
        includes: &[],
        defines: &[],
        codegen: false,
    },
    ComponentSpec {
        dir: "Ast",
        lib: "luauast",
        includes: &["Ast/include"],
        defines: &[],
        codegen: false,
    },
    ComponentSpec {
        dir: "Bytecode",
        lib: "luaubytecode",
        includes: &["Bytecode/include"],
        defines: &[],
        codegen: false,
    },
    ComponentSpec {
        dir: "Inliner",
        lib: "luauinliner",
        includes: &[
            "Inliner/include",
            "Bytecode/include",
            "Bytecode/src",
            "VM/include",
            "VM/src",
        ],
        defines: &[("LUAJITINLINER_API", "extern \"C\"")],
        codegen: false,
    },
    ComponentSpec {
        dir: "CodeGen",
        lib: "luaucodegen",
        includes: &["CodeGen/include", "VM/include", "VM/src"],
        defines: &[("LUACODEGEN_API", "extern \"C\"")],
        codegen: true,
    },
    ComponentSpec {
        dir: "Compiler",
        lib: "luaucompiler",
        includes: &["Compiler/include", "Bytecode/include", "Ast/include"],
        defines: &[("LUACODE_API", "extern \"C\"")],
        codegen: false,
    },
    ComponentSpec {
        dir: "Config",
        lib: "luauconfig",
        includes: &[
            "Config/include",
            "Ast/include",
            "Compiler/include",
            "VM/include",
        ],
        defines: &[],
        codegen: false,
    },
    ComponentSpec {
        dir: "Require",
        lib: "luaurequire",
        includes: &[
            "Require/include",
            "Ast/include",
            "Config/include",
            "VM/include",
        ],
        defines: &[],
        codegen: false,
    },
    ComponentSpec {
        dir: "VM",
        lib: "luauvm",
        includes: &["VM/include"],
        defines: &[],
        codegen: false,
    },
    ComponentSpec {
        dir: "Custom",
        lib: "luaucustom",
        includes: &["VM/include", "VM/src"],
        defines: &[],
        codegen: false,
    },
];

/// Libraries in the order the linker needs them: dependencies after dependents.
pub(crate) const LINK_ORDER: &[&str] = &[
    "luauinliner",
    "luauvm",
    "luaubytecode",
    "luaucompiler",
    "luauast",
    "luaucommon",
    "luauconfig",
    "luaucustom",
    "luaurequire",
];

/// The native code generator, linked last when it is enabled.
pub(crate) const CODEGEN_LIB: &str = "luaucodegen";

/// Files that are not C++ sources but are required for the link to succeed.
pub(crate) const REQUIRED_FILES: &[&str] = &[
    "Custom/src/lflags.cpp",
    "Custom/src/lextra.cpp",
    "VM/include/lua.h",
    "LICENSE.txt",
    "lua_LICENSE.txt",
];

/// Libraries in link order, with the code generator last when it is enabled.
pub(crate) fn link_order(enable_codegen: bool) -> Vec<&'static str> {
    let mut libs = LINK_ORDER.to_vec();
    if enable_codegen {
        libs.push(CODEGEN_LIB);
    }
    libs
}

#[cfg(test)]
mod tests {
    use super::{CODEGEN_LIB, COMPONENTS, LINK_ORDER, link_order};

    #[test]
    fn every_component_is_linked() {
        for component in COMPONENTS.iter().filter(|component| !component.codegen) {
            assert!(
                LINK_ORDER.contains(&component.lib),
                "{} is not in LINK_ORDER",
                component.lib
            );
        }
        assert!(!LINK_ORDER.contains(&CODEGEN_LIB));
    }

    #[test]
    fn link_order_puts_codegen_last() {
        let without = link_order(false);
        let with = link_order(true);
        assert_eq!(without, LINK_ORDER);
        assert_eq!(with.last(), Some(&CODEGEN_LIB));
        assert_eq!(with.len(), without.len() + 1);
    }

    #[test]
    fn link_order_has_no_duplicates() {
        let libs = link_order(true);
        for (index, lib) in libs.iter().enumerate() {
            assert!(
                !libs.iter().skip(index + 1).any(|other| other == lib),
                "{lib} appears twice"
            );
        }
    }
}
