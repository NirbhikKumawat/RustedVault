use crate::comparator::Range;
use crate::row::Row;

pub enum ExecutionPlan {
    PointQuery(Row),
    RangeScan(Range),
    FullTableScan,
}
