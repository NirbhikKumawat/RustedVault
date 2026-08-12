use crate::parser::token::Keyword;
use crate::table::ValueType;

#[derive(Debug, thiserror::Error)]
pub enum KeyValueError {
    #[error("{key:?} not found")]
    KeyNotFound { key: Vec<u8> },
}
#[derive(Debug, thiserror::Error)]
pub enum EntryError {
    #[error("Invalid header")]
    InvalidHeader,
    #[error("buffer too short to decode entry")]
    BufferTooShort,
    #[error("Checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: u32, actual: u32 },
}
#[derive(Debug, thiserror::Error)]
pub enum LogError {
    #[error("file error regarding {file}")]
    FileError { file: String },
}

#[derive(Debug, thiserror::Error)]
pub enum CellError {
    #[error("Expected more data,expected {expected} bytes, got {actual} bytes")]
    DataShortage { expected: usize, actual: usize },
    #[error("Invalid UTF-8 string")]
    InvalidUTF8,
}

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

#[derive(Debug, thiserror::Error)]
pub enum EncodingError {
    #[error("Trailing garbage in decoded key")]
    TrailingKeyGarbage,
    #[error("Trailing garbage in decoded value")]
    TrailingValueGarbage,
    #[error("Some Cell data is missing")]
    MissingCellData,
}

#[derive(Debug, thiserror::Error)]
pub enum ParsingError {
    #[error("Expected semicolon at the end of statement")]
    ExpectedSemicolon,
    #[error("Invalid character {character} in the integer")]
    InvalidIntegerCharacter { character: char },
    #[error("Invalid integer value")]
    InvalidIntegerValue,
    #[error("Unterminated string")]
    UnterminatedString,
    #[error("Unrecognized character {character} ")]
    UnrecognizedCharacter { character: char },
    #[error("Empty statement")]
    EmptyStatement,
    #[error("Invalid statement")]
    InvalidStatement,
    #[error("Expected valid column identifies")]
    InvalidColumnIdentifier,
    #[error("Expected token {tok}")]
    ExpectedToken { tok: String },
    #[error("Expected keyword {kw}")]
    ExpectedKeyword { kw: Keyword },
    #[error("Expected identifier")]
    ExpectedIdentifier,
    #[error("Expected integer or a string")]
    ExpectedIntegerOrString,
    #[error("Multiple primary key definitions")]
    MultiplePrimaryKeyDefinitions,
    #[error("Missing primary keys")]
    MissingPrimaryKeys,
    #[error("Expected comparator")]
    ExpectedComparator,
}

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("Column {column} not found ")]
    ColumnNotFound { column: String },
    #[error("Table {table} already exists")]
    TableAlreadyExists { table: String },
    #[error("Invalid number of primary keys")]
    InvalidPKey,
    #[error("Not a primary key")]
    NotAPrimaryKey,
    #[error("Primary key shouldn't be updated")]
    PrimaryKeyUpdate,
}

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
