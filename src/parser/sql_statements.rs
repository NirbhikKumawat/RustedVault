use crate::condition::Condition;
use crate::table::{Cell, Column, NamedCell};

#[derive(Debug, PartialEq)]
pub struct StmtSelect {
    pub(crate) table: String,
    pub(crate) cols: Vec<String>,
    pub(crate) keys: Vec<Condition>,
}
#[derive(Debug, PartialEq)]
pub struct StmtInsert {
    pub(crate) table: String,
    pub(crate) vals: Vec<Vec<Cell>>,
}
#[derive(Debug, PartialEq)]
pub struct StmtCreateTable {
    pub(crate) table: String,
    pub(crate) cols: Vec<Column>,
    pub(crate) pkeys: Vec<String>,
}
#[derive(Debug, PartialEq)]
pub struct StmtUpdate {
    pub(crate) table: String,
    pub(crate) keys: Vec<NamedCell>,
    pub(crate) vals: Vec<NamedCell>,
}
#[derive(Debug, PartialEq)]
pub struct StmtDelete {
    pub(crate) table: String,
    pub(crate) keys: Vec<Condition>,
}
#[derive(Debug, PartialEq)]
pub struct StmtShowColumns {
    pub(crate) table: String,
}
#[derive(Debug, PartialEq)]
pub enum Stmts {
    Select(StmtSelect),
    Insert(StmtInsert),
    CreateTable(StmtCreateTable),
    Update(StmtUpdate),
    Delete(StmtDelete),
    ShowColumns(StmtShowColumns),
}
