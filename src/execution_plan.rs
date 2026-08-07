use crate::comparator::Range;
use crate::table::Row;

pub enum ExecutionPlan {
    PointQuery(Row),
    RangeScan(Range),
    FullTableScan,
}
