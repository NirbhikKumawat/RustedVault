use crate::lexer::SpannedToken;
use crate::parser::{
    Parser, StmtCreateTable, StmtDelete, StmtInsert, StmtSelect, StmtUpdate, Stmts,
};
use crate::token::{Keyword, Token};
use crate::vault_error::{ParsingError, VaultError};

impl Parser {
    pub fn parse_stmt(&mut self) -> Result<Stmts, VaultError> {
        let result = match self.current() {
            Some(token) => match &token.kind {
                Token::Keyword(keyword) => match keyword {
                    Keyword::SELECT => Ok(Stmts::Select(self.parse_select()?)),
                    Keyword::INSERT => Ok(Stmts::Insert(self.parse_insert()?)),
                    Keyword::UPDATE => Ok(Stmts::Update(self.parse_update()?)),
                    Keyword::DELETE => Ok(Stmts::Delete(self.parse_delete()?)),
                    Keyword::CREATE => Ok(Stmts::CreateTable(self.parse_create_table()?)),
                    _ => return Err(VaultError::ParsingError(ParsingError::InvalidStatement)),
                },
                _ => return Err(VaultError::ParsingError(ParsingError::InvalidStatement)),
            },
            None => return Err(VaultError::ParsingError(ParsingError::EmptyStatement)),
        };
        println!("{result:?}");
        match self.current() {
            Some(SpannedToken {
                kind: Token::Semicolon,
                ..
            }) => {
                self.advance();
                result
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedSemicolon)),
        }
    }
    fn parse_select(&mut self) -> Result<StmtSelect, VaultError> {
        self.expect_keyword(Keyword::SELECT)?;
        let cols = match self.current() {
            Some(SpannedToken {
                kind: Token::Asterisk,
                ..
            }) => {
                self.advance();
                vec![]
            }
            _ => self.expect_comma_lists(Self::expect_identifier)?,
        };
        self.expect_keyword(Keyword::FROM)?;
        let table = self.expect_identifier()?;
        let keys = match self.current() {
            Some(SpannedToken {
                kind: Token::Keyword(Keyword::WHERE),
                ..
            }) => self.parse_where_select()?,
            _ => Vec::new(),
        };
        Ok(StmtSelect { table, cols, keys })
    }
    fn parse_insert(&mut self) -> Result<StmtInsert, VaultError> {
        self.expect_keyword(Keyword::INSERT)?;
        self.expect_keyword(Keyword::INTO)?;
        let table = self.expect_identifier()?;
        self.expect_keyword(Keyword::VALUES)?;
        self.expect_lparen()?;
        let vals = self.expect_comma_lists(Self::expect_value)?;
        self.expect_rparen()?;
        Ok(StmtInsert { table, vals })
    }
    fn parse_update(&mut self) -> Result<StmtUpdate, VaultError> {
        self.expect_keyword(Keyword::UPDATE)?;
        let table = self.expect_identifier()?;
        self.expect_keyword(Keyword::SET)?;
        let vals = self.expect_comma_lists(Self::expect_equal)?;
        let keys = self.parse_where()?;
        Ok(StmtUpdate { table, keys, vals })
    }
    fn parse_delete(&mut self) -> Result<StmtDelete, VaultError> {
        self.expect_keyword(Keyword::DELETE)?;
        self.expect_keyword(Keyword::FROM)?;
        let table = self.expect_identifier()?;
        let keys = self.parse_where()?;
        Ok(StmtDelete { table, keys })
    }
    fn parse_create_table(&mut self) -> Result<StmtCreateTable, VaultError> {
        self.expect_keyword(Keyword::CREATE)?;
        self.expect_keyword(Keyword::TABLE)?;
        let table = self.expect_identifier()?;
        match self.current() {
            Some(SpannedToken {
                kind: Token::LParen,
                ..
            }) => {
                self.advance();
            }
            _ => {
                return Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                    tok: "(".to_string(),
                }));
            }
        }
        let (pkeys, cols) = self.expect_insert_cols()?;

        match self.current() {
            Some(SpannedToken {
                kind: Token::RParen,
                ..
            }) => {
                self.advance();
            }
            _ => {
                return Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                    tok: ")".to_string(),
                }));
            }
        }
        Ok(StmtCreateTable { table, cols, pkeys })
    }
}
