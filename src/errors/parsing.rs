use crate::parser::token::Keyword;

#[derive(Debug, thiserror::Error)]
pub enum ParsingError {
    #[error("Expected semicolon at line {line} col {col}")]
    ExpectedSemicolon { line: usize, col: usize },
    #[error("Expected semicolon at the end of the statement")]
    ExpectedEoS,
    #[error("Invalid character {character} at line {line} and col {col} in the integer")]
    InvalidIntegerCharacter {
        character: char,
        line: usize,
        col: usize,
    },
    #[error("Invalid integer value")]
    InvalidIntegerValue,
    #[error("Unterminated string at line {line} col {col}")]
    UnterminatedString { line: usize, col: usize },
    #[error("Unrecognized character {character} at line {line} and col {col} ")]
    UnrecognizedCharacter {
        character: char,
        line: usize,
        col: usize,
    },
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
    #[error("Unexpected keyword {kw}")]
    UnExpectedKeyword { kw: Keyword },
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
    #[error("Missing keyword at beginning of the statement")]
    MissingKeyword,
}
