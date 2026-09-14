use crate::comparator::{Comparator, Range};
use crate::condition::Condition;
use crate::database::Database;
use crate::errors::database::DatabaseError;
use crate::errors::VaultError;
use crate::parser::sql_statements::StmtSelect;
use crate::planner::{ExecutionPlan, QueryPlan};
use crate::table::{NamedCell, Schema};

pub fn sort_condition(conditions: &mut Vec<Condition>) {
    todo!()
}
pub fn plan_select_query(schema: &Schema, stmt: StmtSelect) -> Result<QueryPlan, VaultError> {
    if stmt.keys.is_empty() {
        return Ok(QueryPlan::new(ExecutionPlan::FullTableScan, Vec::new()));
    }
    if stmt.keys.len() != 1 {
        return Err(VaultError::FeatureIsNotSupported {
            desc: "multiple value comparison".to_string(),
        });
    }
    let key = &stmt.keys[0];
    if key.cmp == Comparator::Equal
        && let Some(idx) = schema.get_col_idx(&key.column)
    {
        return if schema.is_pkey(idx) {
            Ok(QueryPlan::new(
                ExecutionPlan::PointQuery(Database::make_pkey(
                    schema,
                    &[NamedCell::new(key.column.clone(), key.value.clone())],
                )?),
                stmt.keys,
            ))
        } else {
            Ok(QueryPlan::new(ExecutionPlan::FullTableScan, stmt.keys))
        };
    }
    let mut start_cmp = Comparator::GreaterThanOrEqual;
    let mut stop_cmp = Comparator::LessThanOrEqual;
    let mut start = vec![None; schema.cols.len()];
    let mut stop = vec![None; schema.cols.len()];
    let col_idx = schema
        .get_col_idx(&key.column)
        .ok_or(VaultError::DatabaseError(DatabaseError::ColumnNotFound {
            column: key.column.clone(),
        }))?;
    if schema.is_pkey(col_idx) {
        match key.cmp {
            Comparator::Equal => {
                unreachable!()
            }
            Comparator::GreaterThan => {
                start_cmp = Comparator::GreaterThan;
                start[col_idx] = Some(key.value.clone());
            }
            Comparator::LessThan => {
                stop_cmp = Comparator::LessThan;
                stop[col_idx] = Some(key.value.clone());
            }
            Comparator::GreaterThanOrEqual => {
                start_cmp = Comparator::GreaterThanOrEqual;
                start[col_idx] = Some(key.value.clone());
            }
            Comparator::LessThanOrEqual => {
                stop_cmp = Comparator::LessThanOrEqual;
                stop[col_idx] = Some(key.value.clone());
            }
        }
    }
    Ok(QueryPlan::new(
        ExecutionPlan::RangeScan(Range {
            stop_cmp,
            start,
            stop,
            start_cmp,
        }),
        stmt.keys,
    ))
}
