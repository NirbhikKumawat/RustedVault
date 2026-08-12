use crate::comparator::{Comparator, Range};
use crate::database::Database;
use crate::errors::VaultError;
use crate::errors::database::DatabaseError;
use crate::execution_plan::ExecutionPlan;
use crate::parser::sql_statements::{StmtDelete, StmtSelect};
use crate::table::NamedCell;

impl Database {
    pub(super) fn plan_delete_query(
        &mut self,
        stmt: StmtDelete,
    ) -> Result<ExecutionPlan, VaultError> {
        let schema = self.get_schema(stmt.table)?;
        if stmt.keys.is_empty() {
            return Ok(ExecutionPlan::FullTableScan);
        }
        if stmt.keys.len() != 1 {
            return Err(VaultError::FeatureIsNotSupported {
                desc: "multiple value comparison".to_string(),
            });
        }
        let key = &stmt.keys[0];
        if key.cmp == Comparator::Equal {
            return Ok(ExecutionPlan::PointQuery(Self::make_pkey(
                &schema,
                &[NamedCell::new(key.column.clone(), key.value.clone())],
            )?));
        }
        let mut start_cmp = Comparator::GreaterThanOrEqual;
        let mut stop_cmp = Comparator::LessThanOrEqual;
        let mut start = vec![None; schema.cols.len()];
        let mut stop = vec![None; schema.cols.len()];
        let col_idx = schema
            .cols
            .iter()
            .position(|c| c.name == key.column)
            .ok_or(VaultError::DatabaseError(DatabaseError::ColumnNotFound {
                column: key.column.clone(),
            }))?;
        if schema.pkey.contains(&col_idx) {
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
        Ok(ExecutionPlan::RangeScan(Range {
            stop_cmp,
            start,
            stop,
            start_cmp,
        }))
    }
    pub(super) fn plan_select_query(
        &mut self,
        stmt: StmtSelect,
    ) -> Result<ExecutionPlan, VaultError> {
        let schema = self.get_schema(stmt.table)?;
        if stmt.keys.is_empty() {
            return Ok(ExecutionPlan::FullTableScan);
        }
        if stmt.keys.len() != 1 {
            return Err(VaultError::FeatureIsNotSupported {
                desc: "multiple value comparison".to_string(),
            });
        }
        let key = &stmt.keys[0];
        if key.cmp == Comparator::Equal {
            return Ok(ExecutionPlan::PointQuery(Self::make_pkey(
                &schema,
                &[NamedCell::new(key.column.clone(), key.value.clone())],
            )?));
        }
        let mut start_cmp = Comparator::GreaterThanOrEqual;
        let mut stop_cmp = Comparator::LessThanOrEqual;
        let mut start = vec![None; schema.cols.len()];
        let mut stop = vec![None; schema.cols.len()];
        let col_idx = schema
            .cols
            .iter()
            .position(|c| c.name == key.column)
            .ok_or(VaultError::DatabaseError(DatabaseError::ColumnNotFound {
                column: key.column.clone(),
            }))?;
        if schema.pkey.contains(&col_idx) {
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
        Ok(ExecutionPlan::RangeScan(Range {
            stop_cmp,
            start,
            stop,
            start_cmp,
        }))
    }
}
