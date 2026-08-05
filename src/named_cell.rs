use crate::cell::Cell;

#[derive(PartialEq, Debug)]
pub struct NamedCell {
    pub(crate) column: String,
    pub(crate) value: Cell,
}

impl NamedCell {
    pub fn new(column: String, value: Cell) -> NamedCell {
        NamedCell { column, value }
    }
}
