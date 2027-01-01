use crate::errors::VaultError;
use crate::errors::parsing::ParsingError;
use crate::parser::sql_statements::{
    StmtCreateTable, StmtDelete, StmtInsert, StmtSelect, StmtShowColumns, StmtUpdate, Stmts,
};
use crate::parser::token::{Keyword, Token};
use crate::parser::{Parser, SpannedToken};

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
                    Keyword::SHOW => Ok(Stmts::ShowColumns(self.parse_show_columns()?)),
                    kw => {
                        return Err(VaultError::ParsingError(ParsingError::UnExpectedKeyword {
                            kw: kw.clone(),
                        }));
                    }
                },
                _ => return Err(VaultError::ParsingError(ParsingError::MissingKeyword)),
            },
            None => return Err(VaultError::ParsingError(ParsingError::EmptyStatement)),
        };
        match self.current() {
            Some(SpannedToken {
                kind: Token::Semicolon,
                ..
            }) => {
                self.advance();
                result
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedEoS)),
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
        let vals = self.expect_comma_lists(Self::expect_insert_values)?;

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
        let keys = match self.current() {
            Some(SpannedToken {
                kind: Token::Keyword(Keyword::WHERE),
                ..
            }) => self.parse_where_select()?,
            _ => Vec::new(),
        };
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
    fn parse_show_columns(&mut self) -> Result<StmtShowColumns, VaultError> {
        self.expect_keyword(Keyword::SHOW)?;
        self.expect_keyword(Keyword::COLUMNS)?;
        self.expect_keyword(Keyword::FROM)?;
        let table = self.expect_identifier()?;
        Ok(StmtShowColumns { table })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::condition::{Comparator, Condition};
    use crate::parser::Lexer;
    use crate::table::{Cell, CellType, Column, NamedCell, ValueType};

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
            vals: vec![vec![
                Cell::new(CellType::TypeStr("x".to_string())),
                Cell::new(CellType::TypeI64(42)),
                Cell::new(CellType::TypeStr("y".to_string())),
            ]],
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
            keys: vec![Condition {
                cmp: Comparator::Equal,
                column: "id".to_string(),
                value: Cell::new(CellType::TypeI64(1)),
            }],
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
    #[test]
    fn test_show_columns() {
        let sql = r#"SHOW COLUMNS FROM tbl;"#;
        let ast = parse_sql(sql);
        let expected = StmtShowColumns {
            table: "tbl".to_string(),
        };
        match ast {
            Stmts::ShowColumns(table) => {
                assert_eq!(expected, table);
            }
            _ => panic!("Expected ShowColumns"),
        }
    }
}
