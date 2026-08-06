use crate::cell::{Cell, CellType};
use crate::comparator::Comparator;
use crate::condition::Condition;
use crate::lexer::SpannedToken;
use crate::named_cell::NamedCell;
use crate::row::Column;
pub(crate) use crate::sql_statements::{
    StmtCreateTable, StmtDelete, StmtInsert, StmtSelect, StmtUpdate, Stmts,
};
use crate::token::{Keyword, Token};
use crate::value_type::ValueType;
use crate::vault_error::{ParsingError, VaultError};

pub struct Parser {
    tokens: Vec<SpannedToken>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<SpannedToken>) -> Self {
        Self { tokens, pos: 0 }
    }
    fn current(&self) -> Option<&SpannedToken> {
        if self.pos < self.tokens.len() {
            Some(&self.tokens[self.pos])
        } else {
            None
        }
    }
    fn advance(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Option<&SpannedToken> {
        if self.pos + 1 < self.tokens.len() {
            Some(&self.tokens[self.pos + 1])
        } else {
            None
        }
    }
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
    fn parse_where(&mut self) -> Result<Vec<NamedCell>, VaultError> {
        self.advance();
        let list = self.expect_comma_lists(Self::expect_equal)?;
        Ok(list)
    }
    fn parse_where_select(&mut self) -> Result<Vec<Condition>, VaultError> {
        self.advance();
        let list = self.parse_condition()?;
        Ok(vec![list])
    }
    fn parse_condition(&mut self) -> Result<Condition, VaultError> {
        let column = self.expect_identifier()?;
        let cmp = match self.current() {
            Some(SpannedToken {
                kind: Token::Compare(cmp),
                ..
            }) => cmp.clone(),
            _ => return Err(VaultError::ParsingError(ParsingError::ExpectedComparator)),
        };
        self.advance();
        let value = self.expect_value()?;
        Ok(Condition { column, cmp, value })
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
    fn expect_lparen(&mut self) -> Result<(), VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::LParen,
                ..
            }) => {
                self.advance();
                Ok(())
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                tok: "(".to_string(),
            })),
        }
    }
    fn expect_rparen(&mut self) -> Result<(), VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::RParen,
                ..
            }) => {
                self.advance();
                Ok(())
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                tok: ")".to_string(),
            })),
        }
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
    fn expect_insert_cols(&mut self) -> Result<(Vec<String>, Vec<Column>), VaultError> {
        let mut primary_key = false;
        let mut pkeys = Vec::new();
        let mut expect_comma = false;
        let mut cols = Vec::new();
        loop {
            if expect_comma {
                if let Some(SpannedToken {
                    kind: Token::Comma, ..
                }) = self.current()
                {
                    self.advance();
                } else {
                    break;
                }
            }
            if let Some(SpannedToken {
                kind: Token::Keyword(Keyword::PRIMARY),
                ..
            }) = self.current()
            {
                if primary_key {
                    return Err(VaultError::ParsingError(
                        ParsingError::MultiplePrimaryKeyDefinitions,
                    ));
                }
                primary_key = true;
                self.advance();
                pkeys = self.expect_primary_key()?;
            } else {
                let field = self.expect_identifier()?;
                let ftype = self.expect_identifier()?;
                let vtype = match ftype.as_str() {
                    "int64" => ValueType::TypeI64,
                    "string" => ValueType::TypeStr,
                    _ => {
                        return Err(VaultError::ParsingError(
                            ParsingError::ExpectedIntegerOrString,
                        ));
                    }
                };
                cols.push(Column::new(field, vtype));
            }
            expect_comma = true;
        }
        if !primary_key {
            Err(VaultError::ParsingError(ParsingError::MissingPrimaryKeys))
        } else {
            Ok((pkeys, cols))
        }
    }
    fn expect_primary_key(&mut self) -> Result<Vec<String>, VaultError> {
        self.expect_keyword(Keyword::KEY)?;
        self.expect_lparen()?;

        let pkeys = self.expect_comma_lists(Self::expect_identifier)?;
        self.expect_rparen()?;
        Ok(pkeys)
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
    fn expect_value(&mut self) -> Result<Cell, VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::Integer(int),
                ..
            }) => {
                let i = *int;
                self.advance();
                Ok(Cell::new(CellType::TypeI64(i)))
            }
            Some(SpannedToken {
                kind: Token::String(str),
                ..
            }) => {
                let str = str.clone();
                self.advance();
                Ok(Cell::new(CellType::TypeStr(str)))
            }
            _ => Err(VaultError::ParsingError(
                ParsingError::ExpectedIntegerOrString,
            )),
        }
    }
    fn expect_keyword(&mut self, expected: Keyword) -> Result<(), VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::Keyword(kw),
                ..
            }) if kw == &expected => {
                self.advance();
                Ok(())
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedKeyword {
                kw: expected,
            })),
        }
    }
    fn expect_identifier(&mut self) -> Result<String, VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::Identifier(idn),
                ..
            }) => {
                let name = idn.clone();
                self.advance();
                Ok(name)
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedIdentifier)),
        }
    }
    fn expect_equal(&mut self) -> Result<NamedCell, VaultError> {
        let column = self.expect_identifier()?;
        match self.current() {
            Some(SpannedToken {
                kind: Token::Compare(Comparator::Equal),
                ..
            }) => {
                self.advance();
            }
            _ => {
                return Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                    tok: "=".to_string(),
                }));
            }
        }
        match self.current() {
            Some(SpannedToken {
                kind: Token::Integer(int),
                ..
            }) => {
                let i = *int;
                self.advance();
                Ok(NamedCell::new(column, Cell::new(CellType::TypeI64(i))))
            }
            Some(SpannedToken {
                kind: Token::String(str),
                ..
            }) => {
                let s = str.clone();
                self.advance();
                Ok(NamedCell::new(column, Cell::new(CellType::TypeStr(s))))
            }
            _ => Err(VaultError::ParsingError(
                ParsingError::ExpectedIntegerOrString,
            )),
        }
    }
    fn expect_comma_lists<T, F>(&mut self, mut parse_item: F) -> Result<Vec<T>, VaultError>
    where
        F: FnMut(&mut Parser) -> Result<T, VaultError>,
    {
        let mut items = Vec::new();
        items.push(parse_item(self)?);
        while let Some(SpannedToken {
            kind: Token::Comma, ..
        }) = self.current()
        {
            self.advance();
            items.push(parse_item(self)?);
        }
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::value_type::ValueType;

    fn parse_sql(sql: &str) -> Stmts {
        let mut lexer = Lexer::new(sql);
        let tokens = lexer.tokenize().expect("Failed to tokenize statement");
        let mut parser = Parser::new(tokens);
        parser.parse_stmt().expect("Failed to parse statement")
    }
    #[test]
    fn test_parse_select() {
        let sql = "SELECT x,y FROM tbl WHERE id = 1;";
        let ast = parse_sql(sql);
        let expected = StmtSelect {
            table: "tbl".to_string(),
            cols: vec!["x".to_string(), "y".to_string()],
            keys: vec![Condition {
                cmp: Comparator::Equal,
                value: Cell::new(CellType::TypeI64(1)),
                column: "id".to_string(),
            }],
        };
        match ast {
            Stmts::Select(select) => {
                assert_eq!(expected, select);
            }
            _ => {
                panic!("Expected Select");
            }
        }
    }
    #[test]
    fn test_parse_select_all() {
        let sql = "SELECT * FROM tbl WHERE id = 1;";
        let ast = parse_sql(sql);
        let expected = StmtSelect {
            table: "tbl".to_string(),
            cols: vec![],
            keys: vec![Condition {
                cmp: Comparator::Equal,
                value: Cell::new(CellType::TypeI64(1)),
                column: "id".to_string(),
            }],
        };
        match ast {
            Stmts::Select(select) => {
                assert_eq!(expected, select);
            }
            _ => {
                panic!("Expected Select");
            }
        }
    }
    #[test]
    fn test_parse_insert() {
        let sql = r#"INSERT INTO tbl VALUES ("x",42,"y");"#;
        let ast = parse_sql(sql);
        let expected = StmtInsert {
            table: "tbl".to_string(),
            vals: vec![
                Cell::new(CellType::TypeStr("x".to_string())),
                Cell::new(CellType::TypeI64(42)),
                Cell::new(CellType::TypeStr("y".to_string())),
            ],
        };
        match ast {
            Stmts::Insert(insert) => {
                assert_eq!(expected, insert);
            }
            _ => panic!("Expected Insert"),
        }
    }
    #[test]
    fn test_parse_update() {
        let sql = r#"UPDATE tbl SET status = "active",level = 5 WHERE id=42;"#;
        let ast = parse_sql(sql);
        let expected = StmtUpdate {
            table: "tbl".to_string(),
            keys: vec![NamedCell::new(
                String::from("id"),
                Cell::new(CellType::TypeI64(42)),
            )],
            vals: vec![
                NamedCell::new(
                    "status".to_string(),
                    Cell::new(CellType::TypeStr("active".to_string())),
                ),
                NamedCell::new("level".to_string(), Cell::new(CellType::TypeI64(5))),
            ],
        };
        match ast {
            Stmts::Update(update) => {
                assert_eq!(expected, update);
            }
            _ => panic!("Expected Update"),
        }
    }
    #[test]
    fn test_parse_delete() {
        let sql = r#"DELETE FROM tbl WHERE id = 1;"#;
        let ast = parse_sql(sql);
        let expected = StmtDelete {
            table: "tbl".to_string(),
            keys: vec![NamedCell::new(
                "id".to_string(),
                Cell::new(CellType::TypeI64(1)),
            )],
        };
        match ast {
            Stmts::Delete(delete) => {
                assert_eq!(expected, delete);
            }
            _ => panic!("Expected Delete"),
        }
    }
    #[test]
    fn test_create_table() {
        let sql = r#"CREATE TABLE tbl (id int64,name string,roll_no int64, PRIMARY KEY(id));"#;
        let ast = parse_sql(sql);
        let expected = StmtCreateTable {
            table: "tbl".to_string(),
            cols: vec![
                Column::new("id".to_string(), ValueType::TypeI64),
                Column::new("name".to_string(), ValueType::TypeStr),
                Column::new("roll_no".to_string(), ValueType::TypeI64),
            ],
            pkeys: vec!["id".to_string()],
        };
        match ast {
            Stmts::CreateTable(create) => {
                assert_eq!(expected, create);
            }
            _ => panic!("Expected CreateTable"),
        }
    }
}
