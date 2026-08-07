use crate::table::{Column, Row, Schema};

impl Schema {
    pub fn new(table: String, cols: Vec<Column>, pkey: Vec<usize>) -> Self {
        Self { table, cols, pkey }
    }
    pub fn new_row(&self) -> Row {
        let value = (0..self.cols.len()).map(|_| None).collect();
        Row { value }
    }
}
