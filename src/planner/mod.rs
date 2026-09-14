pub mod query_planner;

use crate::comparator::Range;
use crate::condition::Condition;
use crate::table::Row;

pub enum ExecutionPlan {
    PointQuery(Row),
    RangeScan(Range),
    FullTableScan,
}
pub struct QueryPlan {
    pub(crate) data_plan: ExecutionPlan,
    pub(crate) condition: Vec<Condition>,
}
impl QueryPlan {
    pub fn new(data_plan: ExecutionPlan, condition: Vec<Condition>) -> Self {
        Self {
            data_plan,
            condition,
        }
    }
}
