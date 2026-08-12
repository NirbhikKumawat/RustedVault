use crate::parser::token::Keyword;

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
