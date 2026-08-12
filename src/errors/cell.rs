#[derive(Debug, thiserror::Error)]
pub enum CellError {
    #[error("Expected more data,expected {expected} bytes, got {actual} bytes")]
    DataShortage { expected: usize, actual: usize },
    #[error("Invalid UTF-8 string")]
    InvalidUTF8,
}
