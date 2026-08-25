use crate::comparator::Range;
use crate::condition::Condition;
use crate::table::Row;

pub enum ExecutionPlan {
    PointQuery(Row),
    RangeScan(Range),
    FullTableScan,
}
pub struct QueryPlan {
    data_plan: ExecutionPlan,
    condition: Vec<Condition>,
}
