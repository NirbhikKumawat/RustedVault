use crate::cell::Cell;

pub enum Comparator {
    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,
}
pub struct Range {
    pub(crate) start_cmp: Comparator,
    pub(crate) stop_cmp: Comparator,
    pub(crate) start: Vec<Cell>,
    pub(crate) stop: Vec<Cell>,
}
