#![expect(unused_imports, reason = "imports are used only by some feature sets")]

mod multi;
mod once;

pub(crate) use self::multi::{MultiEvent, MultiListener};
pub(crate) use self::once::{OnceEvent, OnceListener};
