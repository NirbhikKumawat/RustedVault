use crate::table::ValueType;

#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    #[error("Expected row of length {expected}, got {actual}")]
    InvalidRowLength { expected: usize, actual: usize },
    #[error("Expected {expected} data, got {actual} data")]
    InvalidColType {
        expected: ValueType,
        actual: ValueType,
    },
    #[error("Invalid length, ")]
    InvalidKey,
}
