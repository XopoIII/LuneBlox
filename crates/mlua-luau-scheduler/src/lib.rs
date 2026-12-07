#![deny(clippy::expect_used, clippy::unwrap_used)]
#![expect(
    clippy::cargo_common_metadata,
    reason = "the crate is published as part of the workspace, not on its own"
)]

mod error_callback;
mod events;
mod exit;
mod functions;
mod queue;
mod scheduler;
mod status;
mod threads;
mod traits;
mod util;

pub use functions::Functions;
pub use scheduler::Scheduler;
pub use status::Status;
pub use threads::ThreadId;
pub use traits::{IntoLuaThread, LuaSchedulerExt, LuaSpawnExt};
