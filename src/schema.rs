use crate::row::{Column, Row};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Schema {
    pub(crate) table: String,
    pub(crate) cols: Vec<Column>,
    pub(crate) pkey: Vec<usize>,
}
impl Schema {
    pub fn new(table: String, cols: Vec<Column>, pkey: Vec<usize>) -> Self {
        Self { table, cols, pkey }
    }
    pub fn new_row(&self) -> Row {
        let value = (0..self.cols.len()).map(|_| None).collect();
        Row { value }
    }
}
