use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

/// A failure while validating or building the vendored Luau sources.
#[derive(Debug)]
pub(crate) enum BuildError {
    /// A variable Cargo sets for build scripts is missing.
    MissingEnv(&'static str),
    /// A variable Cargo sets for build scripts is not valid Unicode.
    NonUnicodeEnv(&'static str),
    /// A filesystem operation failed.
    Io { path: PathBuf, source: io::Error },
    /// A component directory from [`super::components::COMPONENTS`] is missing.
    MissingComponent(PathBuf),
    /// A file the runtime links is missing from the vendored sources.
    MissingFile(PathBuf),
    /// A component directory contains no C++ sources.
    NoSources {
        component: &'static str,
        path: PathBuf,
    },
    /// The C++ compiler rejected a component.
    Compile {
        component: &'static str,
        source: cc::Error,
    },
    /// The configured vector size is not one Luau supports.
    InvalidVectorSize(usize),
    /// A version string does not carry the expected Luau number.
    InvalidVersion(String),
    /// The package version and `VERSION` disagree.
    VersionMismatch { package: u32, vendor: u32 },
    /// Native code generation was requested for an architecture Luau does not support.
    UnsupportedCodegen(String),
    /// An entry of `LUAU_INCLUDE_DIRS` is not a directory.
    InvalidIncludeDir(PathBuf),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingEnv(name) => write!(f, "environment variable {name} is not set"),
            Self::NonUnicodeEnv(name) => {
                write!(f, "environment variable {name} is not valid Unicode")
            }
            Self::Io { path, source } => {
                write!(f, "cannot access {}: {source}", path.display())
            }
            Self::MissingComponent(path) => {
                write!(f, "Luau component is missing: {}", path.display())
            }
            Self::MissingFile(path) => {
                write!(f, "required Luau file is missing: {}", path.display())
            }
            Self::NoSources { component, path } => {
                write!(f, "{component} has no C++ sources in {}", path.display())
            }
            Self::Compile { component, source } => {
                write!(f, "cannot compile {component}: {source}")
            }
            Self::InvalidVectorSize(size) => {
                write!(f, "vector size must be 3 or 4, got {size}")
            }
            Self::InvalidVersion(value) => {
                write!(
                    f,
                    "version '{value}' is not a Luau release number or a +luauNNN package version"
                )
            }
            Self::VersionMismatch { package, vendor } => {
                write!(f, "package pins Luau {package} but VERSION says {vendor}")
            }
            Self::UnsupportedCodegen(target) => {
                write!(
                    f,
                    "native code generation is not supported for target {target}"
                )
            }
            Self::InvalidIncludeDir(path) => {
                write!(
                    f,
                    "LUAU_INCLUDE_DIRS entry is not a directory: {}",
                    path.display()
                )
            }
        }
    }
}

impl Error for BuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Compile { source, .. } => Some(source),
            _ => None,
        }
    }
}
