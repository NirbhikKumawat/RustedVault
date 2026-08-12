pub mod cell;
pub mod database;
pub mod encoding;
pub mod entry;
pub mod key_value;
pub mod log;
pub mod parsing;
pub mod schema;

use crate::errors::cell::CellError;
use crate::errors::database::DatabaseError;
use crate::errors::encoding::EncodingError;
use crate::errors::entry::EntryError;
use crate::errors::key_value::KeyValueError;
use crate::errors::log::LogError;
use crate::errors::parsing::ParsingError;
use crate::errors::schema::SchemaError;

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Entry error: {0}")]
    Entry(#[from] EntryError),
    #[error("Log error: {0}")]
    Log(#[from] LogError),
    #[error("KeyValueError: {0}")]
    KeyValueError(#[from] KeyValueError),
    #[error("CellError: {0}")]
    CellError(#[from] CellError),
    #[error("SchemaError: {0}")]
    SchemaError(#[from] SchemaError),
    #[error("EncodingError: {0}")]
    EncodingError(#[from] EncodingError),
    #[error("ParsingError: {0}")]
    ParsingError(#[from] ParsingError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Database error: {0}")]
    DatabaseError(#[from] DatabaseError),
    #[error("Feature is currently not supported,might be added in future: {desc}")]
    FeatureIsNotSupported { desc: String },
}
