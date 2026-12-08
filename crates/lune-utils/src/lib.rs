#![cfg_attr(not(test), warn(missing_docs, missing_debug_implementations))]
/*!
    Utilities shared by the Lune runtime and its standard libraries.
*/

#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the crate is published as part of the workspace, not on its own"
)]

mod table_builder;
mod truncated;
mod version_string;

pub mod coverage;
/// Output formatting for Lua values and errors.
pub mod fmt;
/// Luau and standard-library path helpers.
pub mod path;
/// Process arguments, environment and JIT state.
pub mod process;

pub use self::table_builder::TableBuilder;
pub use self::truncated::Truncated;
pub use self::version_string::get_version_string;
