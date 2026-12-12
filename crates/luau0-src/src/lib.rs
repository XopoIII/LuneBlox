#![cfg_attr(not(test), warn(missing_docs, missing_debug_implementations))]
/*!
    Minimal Luau sources and build logic for `LuneBlox`'s `mlua-sys`.

    The crates.io `luau0-src` package normally compiles Luau for `mlua`. `LuneBlox` moves to a
    Luau release as soon as the Roblox client does, which is faster than the upstream release
    cadence, so this crate owns the pin instead: `luau/` is the Luau release named in
    `VERSION`, and this file exposes the subset of the `luau0-src` API that `mlua-sys` calls.

    There is deliberately no `build.rs`. `mlua-sys` calls [`Build::build`] from its own build
    script, so the C++ keeps the `mlua-sys` profile override in the workspace `Cargo.toml`.
*/

#![forbid(unsafe_code)]
#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the workspace is checked as one package graph; this crate is internal"
)]

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

mod components;
mod error;
mod platform;
mod version;

pub(crate) use self::error::BuildError;

use self::components::{COMPONENTS, ComponentSpec, REQUIRED_FILES};

/// Luau's build configuration, matching the part of the `luau0-src` API that `mlua-sys` uses.
#[derive(Debug)]
pub struct Build {
    enable_codegen: bool,
    max_cstack_size: usize,
    vector_size: usize,
}

impl Build {
    /// Creates a build with Luau's own defaults: no native code generation, a maximum C stack
    /// of 1,000,000 slots, and the three-component vector.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            enable_codegen: false,
            max_cstack_size: 1_000_000,
            vector_size: 3,
        }
    }

    /// Enables or disables Luau's native code generator.
    #[must_use]
    pub fn enable_codegen(&mut self, enable: bool) -> &mut Self {
        self.enable_codegen = enable;
        self
    }

    /// Sets the maximum number of Lua stack slots that a C function can use.
    #[must_use]
    pub fn set_max_cstack_size(&mut self, size: usize) -> &mut Self {
        self.max_cstack_size = size;
        self
    }

    /// Sets the vector size, which must be 3 or 4.
    #[must_use]
    pub fn set_vector_size(&mut self, size: usize) -> &mut Self {
        self.vector_size = size;
        self
    }

    /// Builds the Luau static libraries for the target Cargo is compiling for.
    ///
    /// # Panics
    ///
    /// Panics with a diagnostic when the vendored sources, the package version, or the
    /// environment Cargo provides is invalid. A build dependency has no other way to report
    /// failure to Cargo.
    #[must_use]
    pub fn build(&mut self) -> Artifacts {
        match self.try_build() {
            Ok(artifacts) => artifacts,
            Err(error) => fail(error),
        }
    }

    /// Validates the environment and vendored tree, then compiles every enabled component.
    fn try_build(&mut self) -> Result<Artifacts, BuildError> {
        validate_vector_size(self.vector_size)?;

        let package_tag = version::package_tag(env!("CARGO_PKG_VERSION"))?;
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let vendor_tag = read_vendor_version(manifest_dir)?;
        if package_tag != vendor_tag {
            return Err(BuildError::VersionMismatch {
                package: package_tag,
                vendor: vendor_tag,
            });
        }

        let out_dir = env_path("OUT_DIR")?;
        let target = env_string("TARGET")?;
        let host = env_string("HOST")?;
        if self.enable_codegen && !platform::supports_codegen(&target) {
            return Err(BuildError::UnsupportedCodegen(target));
        }

        let luau_dir = manifest_dir.join("luau");
        validate_vendor_tree(&luau_dir)?;

        // Cargo tracks the sources, headers, `Custom` shims and the version file. Environment
        // changes that alter the compiler invocation also rebuild, rather than reusing archives
        // built with the old flags.
        println!("cargo:rerun-if-env-changed=LUAU_CXXFLAGS");
        println!("cargo:rerun-if-env-changed=LUAU_INCLUDE_DIRS");
        println!(
            "cargo:rerun-if-changed={}",
            manifest_dir.join("VERSION").display()
        );
        println!("cargo:rerun-if-changed={}", luau_dir.display());

        let build_dir = out_dir.join("luau-build");
        reset_dir(&build_dir)?;
        let base = self.base_config(&luau_dir)?;
        for spec in COMPONENTS
            .iter()
            .filter(|spec| !spec.codegen || self.enable_codegen)
        {
            compile_component(&base, &luau_dir, &build_dir, spec)?;
        }

        Ok(Artifacts {
            lib_dir: build_dir,
            libs: components::link_order(self.enable_codegen),
            cpp_stdlib: platform::cpp_stdlib(&target, &host, |key| env::var(key).ok()),
            luau_version: version::luau_version_string(package_tag),
        })
    }

    /// Creates the compiler configuration every component starts from.
    fn base_config(&self, luau_dir: &Path) -> Result<cc::Build, BuildError> {
        let mut config = cc::Build::new();
        config
            .warnings(false)
            .cargo_metadata(false)
            .std("c++17")
            .cpp(true);
        config.include(luau_dir.join("Common").join("include"));
        config.define("LUA_API", "extern \"C\"");

        let max_cstack_size = self.max_cstack_size.to_string();
        config.define("LUAI_MAXCSTACK", max_cstack_size.as_str());
        let vector_size = self.vector_size.to_string();
        config.define("LUA_VECTOR_SIZE", vector_size.as_str());

        if cfg!(debug_assertions) {
            config.define("LUAU_ENABLE_ASSERT", None::<&str>);
        } else {
            config.flag_if_supported("-fno-math-errno");
        }

        apply_env_flags(&mut config)?;
        Ok(config)
    }
}

impl Default for Build {
    fn default() -> Self {
        Self::new()
    }
}

/// The static libraries and link settings produced by [`Build::build`].
#[derive(Debug)]
pub struct Artifacts {
    lib_dir: PathBuf,
    libs: Vec<&'static str>,
    cpp_stdlib: Option<String>,
    luau_version: String,
}

impl Artifacts {
    /// Prints the `cargo:rustc-link-*` directives that Cargo turns into linker arguments.
    pub fn print_cargo_metadata(&self) {
        println!("cargo:rustc-link-search=native={}", self.lib_dir.display());
        for lib in &self.libs {
            println!("cargo:rustc-link-lib=static={lib}");
        }
        if let Some(stdlib) = &self.cpp_stdlib {
            println!("cargo:rustc-link-lib={stdlib}");
        }
        println!("cargo:rustc-env=LUAU_VERSION={}", self.luau_version);
    }
}

/// Reports a failed build to Cargo.
#[expect(
    clippy::panic,
    reason = "a build dependency reports failure to Cargo by panicking"
)]
fn fail(error: BuildError) -> ! {
    panic!("luau0-src: {error}");
}

fn validate_vector_size(size: usize) -> Result<(), BuildError> {
    if size == 3 || size == 4 {
        Ok(())
    } else {
        Err(BuildError::InvalidVectorSize(size))
    }
}

fn env_path(name: &'static str) -> Result<PathBuf, BuildError> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or(BuildError::MissingEnv(name))
}

fn env_string(name: &'static str) -> Result<String, BuildError> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Err(BuildError::MissingEnv(name)),
        Err(env::VarError::NotUnicode(_)) => Err(BuildError::NonUnicodeEnv(name)),
    }
}

fn read_vendor_version(manifest_dir: &Path) -> Result<u32, BuildError> {
    let path = manifest_dir.join("VERSION");
    let contents = fs::read_to_string(&path).map_err(|source| BuildError::Io { path, source })?;
    version::vendor_tag(contents.trim())
}

fn validate_vendor_tree(luau_dir: &Path) -> Result<(), BuildError> {
    require_dir(&luau_dir.join("Common").join("include"))?;
    for spec in COMPONENTS {
        require_dir(&luau_dir.join(spec.dir))?;
        for &include in spec.includes {
            require_dir(&luau_dir.join(include))?;
        }
    }
    for &file in REQUIRED_FILES {
        let path = luau_dir.join(file);
        if !path.is_file() {
            return Err(BuildError::MissingFile(path));
        }
    }
    Ok(())
}

fn require_dir(path: &Path) -> Result<(), BuildError> {
    if path.is_dir() {
        Ok(())
    } else {
        Err(BuildError::MissingComponent(path.to_path_buf()))
    }
}

fn reset_dir(path: &Path) -> Result<(), BuildError> {
    if path.exists() {
        fs::remove_dir_all(path).map_err(|source| BuildError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    }
    fs::create_dir_all(path).map_err(|source| BuildError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn apply_env_flags(config: &mut cc::Build) -> Result<(), BuildError> {
    match env::var("LUAU_CXXFLAGS") {
        Ok(flags) => {
            for flag in flags.split_whitespace() {
                config.flag(flag);
            }
        }
        Err(env::VarError::NotPresent) => {}
        Err(env::VarError::NotUnicode(_)) => {
            return Err(BuildError::NonUnicodeEnv("LUAU_CXXFLAGS"));
        }
    }

    match env::var_os("LUAU_INCLUDE_DIRS") {
        None => {}
        Some(dirs) if dirs.is_empty() => {}
        Some(dirs) => {
            for dir in env::split_paths(&dirs) {
                if !dir.is_dir() {
                    return Err(BuildError::InvalidIncludeDir(dir));
                }
                config.include(dir);
            }
        }
    }
    Ok(())
}

fn compile_component(
    base: &cc::Build,
    luau_dir: &Path,
    build_dir: &Path,
    spec: &ComponentSpec,
) -> Result<(), BuildError> {
    let source_dir = luau_dir.join(spec.dir).join("src");
    let sources = cpp_sources(&source_dir, spec.dir)?;

    let mut config = base.clone();
    for &include in spec.includes {
        config.include(luau_dir.join(include));
    }
    for &(name, value) in spec.defines {
        config.define(name, value);
    }
    config.out_dir(build_dir);
    for source in sources {
        config.file(source);
    }

    config
        .try_compile(spec.lib)
        .map_err(|source| BuildError::Compile {
            component: spec.dir,
            source,
        })
}

fn cpp_sources(dir: &Path, component: &'static str) -> Result<Vec<PathBuf>, BuildError> {
    let entries = fs::read_dir(dir).map_err(|source| BuildError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    let mut sources = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| BuildError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(OsStr::to_str) == Some("cpp") {
            sources.push(path);
        }
    }
    sources.sort();

    if sources.is_empty() {
        return Err(BuildError::NoSources {
            component,
            path: dir.to_path_buf(),
        });
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::components::COMPONENTS;
    use super::error::BuildError;
    use super::{Build, read_vendor_version, validate_vendor_tree, version};

    fn manifest_dir() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn package_and_vendor_versions_agree() {
        let package = version::package_tag(env!("CARGO_PKG_VERSION")).unwrap();
        let vendor = read_vendor_version(manifest_dir()).unwrap();
        assert_eq!(package, vendor);
    }

    #[test]
    fn vendor_tree_is_complete() {
        validate_vendor_tree(&manifest_dir().join("luau")).unwrap();
    }

    #[test]
    fn vendor_tree_is_pruned() {
        let luau = manifest_dir().join("luau");
        for absent in [
            "Analysis", "CLI", "bench", "fuzz", "extern", "tools", "tests",
        ] {
            assert!(
                !luau.join(absent).exists(),
                "{absent} should not be vendored"
            );
        }
    }

    #[test]
    fn component_directories_exist() {
        let luau = manifest_dir().join("luau");
        for spec in COMPONENTS {
            assert!(luau.join(spec.dir).is_dir(), "{} is missing", spec.dir);
        }
    }

    #[test]
    fn vector_size_is_validated_before_the_environment() {
        let mut build = Build::default();
        let _ = build.set_vector_size(2);
        assert!(matches!(
            build.try_build(),
            Err(BuildError::InvalidVectorSize(2))
        ));
    }
}
