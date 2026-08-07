use crate::table::Cell;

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
