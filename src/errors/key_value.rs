#[derive(Debug, thiserror::Error)]
pub enum KeyValueError {
    #[error("{key:?} not found")]
    KeyNotFound { key: Vec<u8> },
}
