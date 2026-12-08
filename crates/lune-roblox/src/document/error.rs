use thiserror::Error;

#[cfg(feature = "mlua")]
use mlua::prelude::*;

/// An error produced while reading, writing or converting a Roblox document.
#[derive(Debug, Clone, Error)]
pub enum DocumentError {
    /// The document kind could not be determined.
    #[error("Unknown document kind")]
    UnknownKind,
    /// The document format could not be determined.
    #[error("Unknown document format")]
    UnknownFormat,
    /// Reading the document from a buffer failed.
    #[error("Failed to read document from buffer - {0}")]
    ReadError(String),
    /// Writing the document to a buffer failed.
    #[error("Failed to write document to buffer - {0}")]
    WriteError(String),
    /// The document is not a place.
    #[error("Failed to convert into a DataModel - the given document is not a place")]
    IntoDataModelInvalidArgs,
    /// The document is a model, not a place.
    #[error("Failed to convert into array of Instances - the given document is a model")]
    IntoInstanceArrayInvalidArgs,
    /// The given instance is not a `DataModel`.
    #[error("Failed to convert into a place - the given instance is not a `DataModel`")]
    FromDataModelInvalidArgs,
    /// One of the given instances is a `DataModel`.
    #[error("Failed to convert into a model - a given instance is a `DataModel`")]
    FromInstanceArrayInvalidArgs,
}

#[cfg(feature = "mlua")]
impl From<DocumentError> for LuaError {
    fn from(value: DocumentError) -> Self {
        Self::RuntimeError(value.to_string())
    }
}
