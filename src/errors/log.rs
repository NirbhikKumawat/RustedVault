#[derive(Debug, thiserror::Error)]
pub enum LogError {
    #[error("file error regarding {file}")]
    FileError { file: String },
}
