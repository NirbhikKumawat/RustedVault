use crate::condition::{Comparator, Range, compare};
use crate::database::Database;
use crate::errors::VaultError;
use crate::errors::database::DatabaseError;
use crate::errors::schema::SchemaError;
use crate::planner::{ExecutionPlan, QueryPlan};
use crate::table::{Column, NamedCell, Row, Schema};

impl Database {
    pub(super) fn get_schema(&mut self, table: String) -> Result<Schema, VaultError> {
        if !self.tables.contains_key(&table) {
            let mut key = "@schema_".as_bytes().to_vec();
            key.extend(table.as_bytes());
            let val = self.kv.get(key)?;
            let schema: Schema = serde_json::from_slice(val.as_slice())?;
            self.tables.insert(table.clone(), schema);
        }
        let schema = self.tables[&table].clone();
        Ok(schema)
    }
    pub(super) fn lookup_columns(
        cols: &[Column],
        names: &Vec<String>,
    ) -> Result<Vec<usize>, VaultError> {
        let mut indices = Vec::with_capacity(cols.len());
        for name in names {
            if let Some(idx) = cols.iter().position(|x| x.name == *name) {
                indices.push(idx);
            } else {
                return Err(VaultError::DatabaseError(DatabaseError::ColumnNotFound {
                    column: name.to_string(),
                }));
            }
        }
        Ok(indices)
    }
    pub fn make_pkey(schema: &Schema, pkey: &[NamedCell]) -> Result<Row, VaultError> {
        if pkey.len() != schema.pkey.len() {
            return Err(VaultError::SchemaError(SchemaError::InvalidPKey {
                expected: schema.pkey.len(),
                actual: pkey.len(),
            }));
        }
        let mut row = schema.new_row();
        for key in schema.pkey.iter() {
            let col = &schema.cols[*key];
            if let Some(idx) = pkey.iter().position(|expr| {
                expr.column == col.name && expr.value.value.get_type() == col.col_type()
            }) {
                row.value[*key] = Some(pkey[idx].value.clone());
            } else {
                return Err(VaultError::SchemaError(SchemaError::NoPrimaryKeyFound {
                    pkey: col.name.clone(),
                    ktype: col.col_type().clone(),
                }));
            }
        }
        Ok(row)
    }
    pub(super) fn fill_non_pkey(
        schema: &Schema,
        updates: &Vec<NamedCell>,
        row: &mut Row,
    ) -> Result<(), VaultError> {
        for update in updates {
            if let Some(idx) = schema.cols.iter().position(|expr| {
                expr.name == update.column && expr.col_type() == update.value.value.get_type()
            }) {
                if schema.pkey.contains(&idx) {
                    return Err(VaultError::DatabaseError(DatabaseError::PrimaryKeyUpdate {
                        pkey: update.column.clone(),
                    }));
                }
                row.value[idx] = Some(update.value.clone());
            } else {
                return Err(VaultError::DatabaseError(DatabaseError::ColumnNotFound {
                    column: update.column.clone(),
                }));
            }
        }
        Ok(())
    }
    pub(super) fn filter_columns(
        indices: &Vec<usize>,
        mut rows: Vec<Row>,
    ) -> Result<Vec<Row>, VaultError> {
        let mut filtered = Vec::new();
        for row in rows.iter_mut() {
            let mut rf = Vec::with_capacity(indices.len());
            for idx in indices {
                rf.push(row.value[*idx].take());
            }
            filtered.push(Row::new(rf));
        }
        Ok(filtered)
    }
    pub(super) fn exec_select_plan(
        &mut self,
        execution_plan: ExecutionPlan,
        schema: &Schema,
    ) -> Result<Vec<Row>, VaultError> {
        match execution_plan {
            ExecutionPlan::FullTableScan => {
                let start_cmp = Comparator::GreaterThanOrEqual;
                let stop_cmp = Comparator::LessThanOrEqual;
                let start = vec![None; schema.cols.len()];
                let stop = vec![None; schema.cols.len()];
                let range = Range {
                    stop,
                    start,
                    start_cmp,
                    stop_cmp,
                };
                Ok(self.range(schema, range)?)
            }
            ExecutionPlan::PointQuery(mut row) => {
                self.select(schema, &mut row)?;
                Ok(vec![row])
            }
            ExecutionPlan::RangeScan(range) => Ok(self.range(schema, range)?),
        }
    }
    pub(super) fn exec_select_query_plan(
        &mut self,
        query: QueryPlan,
        schema: &Schema,
    ) -> Result<Vec<Row>, VaultError> {
        let execution_plan = query.data_plan;
        let rows = self.exec_select_plan(execution_plan, schema)?;
        let keys = query.condition;
        let mut ans = Vec::new();
        for row in rows {
            let mut matches = true;
            for key in &keys {
                if !compare(schema, &row, key) {
                    matches = false;
                    break;
                }
            }
            if matches {
                ans.push(row);
            }
        }
        Ok(ans)
    }
}
