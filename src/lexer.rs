use crate::comparator::Comparator;
use crate::token::{Keyword, Token};
use crate::vault_error::{ParsingError, VaultError};

pub struct Lexer {
    input: Vec<u8>,
    pos: usize,
    line: usize,
    col: usize,
}

#[derive(Debug)]
pub struct SpannedToken {
    pub(crate) kind: Token,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.as_bytes().to_vec(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }
    fn current(&self) -> Option<u8> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }
    fn advance(&mut self) {
        if self.pos < self.input.len() {
            if self.input[self.pos] == b'\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
            self.pos += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        if self.pos + 1 < self.input.len() {
            Some(self.input[self.pos + 1])
        } else {
            None
        }
    }
    pub fn tokenize(&mut self) -> Result<Vec<SpannedToken>, VaultError> {
        let mut tokens = Vec::new();
        while let Some(c) = self.current() {
            match c {
                b' ' | b'\t' | b'\r' | b'\n' => self.advance(),
                b'=' => {
                    tokens.push(SpannedToken {
                        kind: Token::Compare(Comparator::Equal),
                        line: self.line,
                        col: self.col,
                    });
                    self.advance();
                }
                b'*' => {
                    tokens.push(SpannedToken {
                        kind: Token::Asterisk,
                        line: self.line,
                        col: self.col,
                    });
                    self.advance();
                }
                b'<' => {
                    if let Some(b'=') = self.peek() {
                        tokens.push(SpannedToken {
                            kind: Token::Compare(Comparator::LessThanOrEqual),
                            line: self.line,
                            col: self.col,
                        });
                        self.advance();
                    } else {
                        tokens.push(SpannedToken {
                            kind: Token::Compare(Comparator::LessThan),
                            line: self.line,
                            col: self.col,
                        });
                    }
                    self.advance();
                }
                b'>' => {
                    if let Some(b'=') = self.peek() {
                        tokens.push(SpannedToken {
                            kind: Token::Compare(Comparator::GreaterThanOrEqual),
                            line: self.line,
                            col: self.col,
                        });
                        self.advance();
                    } else {
                        tokens.push(SpannedToken {
                            kind: Token::Compare(Comparator::GreaterThan),
                            line: self.line,
                            col: self.col,
                        });
                    }
                    self.advance();
                }
                b',' => {
                    tokens.push(SpannedToken {
                        kind: Token::Comma,
                        line: self.line,
                        col: self.col,
                    });
                    self.advance();
                }
                b'(' => {
                    tokens.push(SpannedToken {
                        kind: Token::LParen,
                        line: self.line,
                        col: self.col,
                    });
                    self.advance();
                }
                b')' => {
                    tokens.push(SpannedToken {
                        kind: Token::RParen,
                        line: self.line,
                        col: self.col,
                    });
                    self.advance();
                }
                b'0'..=b'9' | b'-' | b'+' => {
                    let (tok, line, col) = self.read_number()?;
                    tokens.push(SpannedToken {
                        kind: tok,
                        line,
                        col,
                    });
                }
                b'"' => {
                    let (tok, line, col) = self.read_string()?;
                    tokens.push(SpannedToken {
                        kind: tok,
                        line,
                        col,
                    })
                }
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                    let (tok, line, col) = self.read_identifier()?;
                    tokens.push(SpannedToken {
                        kind: tok,
                        col,
                        line,
                    })
                }
                b';' => {
                    tokens.push(SpannedToken {
                        kind: Token::Semicolon,
                        line: self.line,
                        col: self.col,
                    });
                    self.advance();
                    break;
                }
                c => {
                    return Err(VaultError::ParsingError(
                        ParsingError::UnrecognizedCharacter {
                            character: c as char,
                        },
                    ));
                }
            }
        }
        Ok(tokens)
    }
    fn read_string(&mut self) -> Result<(Token, usize, usize), VaultError> {
        let start_line = self.line;
        let start_col = self.col;
        self.advance();
        let mut s = String::new();
        loop {
            match self.current() {
                None => {
                    return Err(VaultError::ParsingError(ParsingError::UnterminatedString));
                }
                Some(b'"') => {
                    self.advance();
                    return Ok((Token::String(s), start_line, start_col));
                }
                Some(c) => {
                    s.push(c as char);
                    self.advance();
                }
            }
        }
    }
    fn read_number(&mut self) -> Result<(Token, usize, usize), VaultError> {
        let start_line = self.line;
        let start_col = self.col;
        let mut s = String::new();
        if let Some(b'-') = self.current() {
            s.push('-');
            self.advance();
        } else if let Some(b'+') = self.current() {
            s.push('+');
            self.advance();
        }
        loop {
            match self.current() {
                Some(c @ b'0'..=b'9') => {
                    s.push(c as char);
                    self.advance();
                }
                Some(c) => match c {
                    b' ' | b'\t' | b'\n' | b'\r' | b',' | b';' | b')' => break,
                    i => {
                        return Err(VaultError::ParsingError(
                            ParsingError::InvalidIntegerCharacter {
                                character: i as char,
                            },
                        ));
                    }
                },
                None => {
                    return Err(VaultError::ParsingError(ParsingError::ExpectedSemicolon));
                }
            }
        }
        let value: i64 = match s.parse() {
            Ok(i) => i,
            Err(_) => return Err(VaultError::ParsingError(ParsingError::InvalidIntegerValue)),
        };
        Ok((Token::Integer(value), start_line, start_col))
    }
    fn read_identifier(&mut self) -> Result<(Token, usize, usize), VaultError> {
        let start_line = self.line;
        let start_col = self.col;
        let mut result = String::new();
        while let Some(c) = self.current() {
            if c.is_ascii_alphanumeric() || c == b'_' {
                result.push(c as char);
                self.advance();
            } else {
                break;
            }
        }
        let s = result.to_lowercase();
        match s.as_str() {
            "select" => Ok((Token::Keyword(Keyword::SELECT), start_line, start_col)),
            "from" => Ok((Token::Keyword(Keyword::FROM), start_line, start_col)),
            "where" => Ok((Token::Keyword(Keyword::WHERE), start_line, start_col)),
            "insert" => Ok((Token::Keyword(Keyword::INSERT), start_line, start_col)),
            "into" => Ok((Token::Keyword(Keyword::INTO), start_line, start_col)),
            "update" => Ok((Token::Keyword(Keyword::UPDATE), start_line, start_col)),
            "delete" => Ok((Token::Keyword(Keyword::DELETE), start_line, start_col)),
            "create" => Ok((Token::Keyword(Keyword::CREATE), start_line, start_col)),
            "table" => Ok((Token::Keyword(Keyword::TABLE), start_line, start_col)),
            "values" => Ok((Token::Keyword(Keyword::VALUES), start_line, start_col)),
            "set" => Ok((Token::Keyword(Keyword::SET), start_line, start_col)),
            "primary" => Ok((Token::Keyword(Keyword::PRIMARY), start_line, start_col)),
            "key" => Ok((Token::Keyword(Keyword::KEY), start_line, start_col)),
            "and" => Ok((Token::Keyword(Keyword::AND), start_line, start_col)),
            _ => Ok((Token::Identifier(result), start_line, start_col)),
        }
    }
}
