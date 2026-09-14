use crate::table::{Cell, Row, Schema};

#[derive(Debug, PartialEq, Clone)]
pub enum Comparator {
    Equal,
    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,
}
pub struct Range {
    pub(crate) start_cmp: Comparator,
    pub(crate) stop_cmp: Comparator,
    pub(crate) start: Vec<Option<Cell>>,
    pub(crate) stop: Vec<Option<Cell>>,
}

pub fn compare(schema: &Schema, row: &Row, key: &Condition) -> bool {
    let column = &key.column;
    let idx = schema.get_col_idx(column);
    let cmp = &key.cmp;
    let value = &key.value;

    match idx {
        Some(idx) => match &row.value[idx] {
            Some(val) => match cmp {
                Comparator::Equal => value.value == val.value,
                _ => value.value != val.value,
            },
            _ => false,
        },
        _ => false,
    }
}
#[derive(Debug, PartialEq)]
pub struct Condition {
    pub column: String,
    pub cmp: Comparator,
    pub value: Cell,
}
