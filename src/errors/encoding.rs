#[derive(Debug, thiserror::Error)]
pub enum EncodingError {
    #[error("Trailing garbage in decoded key")]
    TrailingKeyGarbage,
    #[error("Trailing garbage in decoded value")]
    TrailingValueGarbage,
    #[error("Some Cell data is missing")]
    MissingCellData,
}
