#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the crate is published as part of the workspace, not on its own"
)]

mod table_builder;
mod truncated;
mod version_string;

pub mod coverage;
pub mod fmt;
pub mod path;
pub mod process;

pub use self::table_builder::TableBuilder;
pub use self::truncated::Truncated;
pub use self::version_string::get_version_string;
