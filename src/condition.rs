use crate::cell::Cell;
use crate::comparator::Comparator;

#[derive(Debug, PartialEq)]
pub struct Condition {
    pub column: String,
    pub cmp: Comparator,
    pub value: Cell,
}
