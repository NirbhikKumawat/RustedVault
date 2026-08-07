use crate::table::{Cell, NamedCell};

impl NamedCell {
    pub fn new(column: String, value: Cell) -> NamedCell {
        NamedCell { column, value }
    }
}
