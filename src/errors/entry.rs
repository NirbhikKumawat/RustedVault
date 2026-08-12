#[derive(Debug, thiserror::Error)]
pub enum EntryError {
    #[error("Invalid header")]
    InvalidHeader,
    #[error("buffer too short to decode entry")]
    BufferTooShort,
    #[error("Checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: u32, actual: u32 },
}
