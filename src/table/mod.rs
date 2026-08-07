pub mod cell;
pub mod named_cell;
pub mod row;
pub mod schema;
pub mod types;

use serde::{Deserialize, Serialize};
use std::fmt::Display;

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub enum ValueType {
    TypeI64,
    TypeStr,
}

#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub enum CellType {
    TypeI64(i64),
    TypeStr(String),
}
#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub struct Cell {
    pub value: CellType,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Row {
    pub(crate) value: Vec<Option<Cell>>,
}

#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub struct Column {
    pub(crate) name: String,
    col_type: ValueType,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Schema {
    pub(crate) table: String,
    pub(crate) cols: Vec<Column>,
    pub(crate) pkey: Vec<usize>,
}
#[derive(PartialEq, Debug)]
pub struct NamedCell {
    pub(crate) column: String,
    pub(crate) value: Cell,
}
