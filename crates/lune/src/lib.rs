#![cfg_attr(not(test), warn(missing_docs, missing_debug_implementations))]
/*!
    The Lune runtime and CLI library.
*/

#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the crate is published as part of the workspace, not on its own"
)]

/// Directories used for cache, state and history.
pub mod dirs;
mod rt;

#[cfg(test)]
mod tests;

pub use crate::rt::{
    Runtime, RuntimeError, RuntimeResult, RuntimeReturnValues, apply_roblox_fflags,
};
