pub(crate) use rbx_dom_weak::types::{Variant as DomValue, VariantType as DomType};

/// Extra conversion helpers for DOM values.
pub mod extension;

#[cfg(feature = "mlua")]
/// Roblox attributes.
pub mod attributes;
#[cfg(feature = "mlua")]
/// Conversions between Lua and DOM values.
pub mod conversion;
#[cfg(feature = "mlua")]
/// Error and result types for conversions.
pub mod result;
#[cfg(feature = "mlua")]
/// Implementations of the Roblox datatypes.
pub mod types;

#[cfg(feature = "mlua")]
mod util;

#[cfg(feature = "mlua")]
use result::*;

#[cfg(feature = "mlua")]
pub use crate::shared::userdata::*;
