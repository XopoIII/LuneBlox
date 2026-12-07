#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the crate is published as part of the workspace, not on its own"
)]

pub mod dirs;
mod rt;

#[cfg(test)]
mod tests;

pub use crate::rt::{
    Runtime, RuntimeError, RuntimeResult, RuntimeReturnValues, apply_roblox_fflags,
};
