pub mod lexer;
pub mod parser_helpers;
pub mod parser_stmts;

pub(crate) use crate::sql_statements::{
    StmtCreateTable, StmtDelete, StmtInsert, StmtSelect, StmtUpdate, Stmts,
};
use crate::token::Token;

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
}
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::{Cell, CellType};
    use crate::comparator::Comparator;
    use crate::condition::Condition;
    use crate::named_cell::NamedCell;
    use crate::row::Column;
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
