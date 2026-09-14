use crate::table::{Column, Row, Schema};

impl Schema {
    pub fn new(table: String, cols: Vec<Column>, pkey: Vec<usize>) -> Self {
        Self { table, cols, pkey }
    }
    pub fn new_row(&self) -> Row {
        let value = (0..self.cols.len()).map(|_| None).collect();
        Row { value }
    }
    pub fn get_col_idx(&self, column: &String) -> Option<usize> {
        self.cols.iter().position(|x| x.name == *column)
    }
    pub fn is_pkey(&self, idx: usize) -> bool {
        self.pkey.contains(&idx)
    }
}
