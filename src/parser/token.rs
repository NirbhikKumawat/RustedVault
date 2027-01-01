use crate::condition::Comparator;
use std::fmt::Display;

#[derive(Debug, PartialEq, Clone)]
pub enum Keyword {
    SELECT,
    FROM,
    WHERE,
    INSERT,
    INTO,
    UPDATE,
    DELETE,
    CREATE,
    TABLE,
    VALUES,
    SET,
    PRIMARY,
    KEY,
    AND,
    SHOW,
    COLUMNS,
}
impl Display for Keyword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Keyword::SELECT => "SELECT",
            Keyword::FROM => "FROM",
            Keyword::WHERE => "WHERE",
            Keyword::INSERT => "INSERT",
            Keyword::INTO => "INTO",
            Keyword::UPDATE => "UPDATE",
            Keyword::DELETE => "DELETE",
            Keyword::CREATE => "CREATE",
            Keyword::TABLE => "TABLE",
            Keyword::VALUES => "VALUES",
            Keyword::SET => "SET",
            Keyword::PRIMARY => "PRIMARY",
            Keyword::KEY => "KEY",
            Keyword::AND => "AND",
            Keyword::SHOW => "SHOW",
            Keyword::COLUMNS => "COLUMNS",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, PartialEq)]
pub enum Token {
    Compare(Comparator),
    Comma,
    Semicolon,
    LParen,
    RParen,
    Asterisk,
    Identifier(String),
    String(String),
    Integer(i64),
    Keyword(Keyword),
}
