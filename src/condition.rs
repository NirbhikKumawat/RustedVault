use crate::comparator::Comparator;
use crate::table::Cell;

#[derive(Debug, PartialEq)]
pub struct Condition {
    pub column: String,
    pub cmp: Comparator,
    pub value: Cell,
}
