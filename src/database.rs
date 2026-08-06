use crate::comparator::{Comparator, Range};
use crate::execution_plan::ExecutionPlan;
use crate::key_value::{KeyValue, UpdateMode};
use crate::named_cell::NamedCell;
use crate::parser::{StmtCreateTable, StmtDelete, StmtInsert, StmtSelect, StmtUpdate, Stmts};
use crate::row::{Column, Row};
use crate::schema::Schema;
use crate::sql_result::SQLResult;
use crate::vault_error::{DatabaseError, SchemaError, VaultError};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Database {
    kv: KeyValue,
    tables: HashMap<String, Schema>,
}

impl Database {
    pub fn new(kv: KeyValue) -> Self {
        Self {
            kv,
            tables: HashMap::new(),
        }
    }
    pub fn open(&mut self) -> Result<(), VaultError> {
        self.kv.open()
    }
    pub fn close(&mut self) -> Result<(), VaultError> {
        self.kv.close()
    }
    pub fn select(&self, schema: &Schema, row: &mut Row) -> Result<(), VaultError> {
        let key = row.encode_key(schema)?;
        let val = self.kv.get(key.clone())?;
        row.decode_key(schema, key)?;
        row.decode_value(schema, val)?;
        Ok(())
    }
    pub fn insert(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let value = row.encode_value(schema)?;
        self.kv.set_ex(key, value, UpdateMode::Insert)
    }
    pub fn update(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let value = row.encode_value(schema)?;
        self.kv.set_ex(key, value, UpdateMode::Update)
    }
    pub fn upsert(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let value = row.encode_value(schema)?;
        self.kv.set_ex(key, value, UpdateMode::Upsert)
    }
    pub fn delete(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        self.kv.delete(key)?;
        Ok(true)
    }
    pub fn range(&self, schema: &Schema, range: Range) -> Result<Vec<Row>, VaultError> {
        let start_positive = match range.start_cmp {
            Comparator::GreaterThanOrEqual => false,
            Comparator::GreaterThan => true,
            _ => {
                unreachable!()
            }
        };
        let stop_positive = match range.stop_cmp {
            Comparator::LessThanOrEqual => true,
            Comparator::LessThan => false,
            _ => {
                unreachable!()
            }
        };
        let start = Row::encode_key_prefix(schema, &range.start, start_positive)?;
        let stop = Row::encode_key_prefix(schema, &range.stop, stop_positive)?;
        let desc = !matches!(
            range.start_cmp,
            Comparator::GreaterThan | Comparator::GreaterThanOrEqual
        );
        let encoded = self.kv.range(start, stop, desc)?;
        let mut rows = Vec::with_capacity(encoded.1.len());
        for (keys, vals) in encoded.0.into_iter().zip(encoded.1) {
            let mut row = schema.new_row();
            row.decode_key(schema, keys)?;
            row.decode_value(schema, vals)?;
            rows.push(row);
        }
        Ok(rows)
    }
    pub fn exec_sql(&mut self, stmt: Stmts) -> Result<SQLResult, VaultError> {
        let mut values = Vec::new();
        let mut updated = 0;
        let mut header = Vec::new();
        match stmt {
            Stmts::Select(mut select) => {
                let schema = self.get_schema(select.table.clone())?;
                if select.cols.is_empty() {
                    select.cols = schema.cols.iter().map(|c| c.name.clone()).collect();
                }
                header = select.cols.clone();
                values = self.exec_select(select)?;
            }
            Stmts::CreateTable(create) => {
                updated = self.exec_create_table(create)?;
            }
            Stmts::Delete(delete) => {
                updated = self.exec_delete(delete)?;
            }
            Stmts::Insert(insert) => {
                updated = self.exec_insert(insert)?;
            }
            Stmts::Update(update) => {
                updated = self.exec_update(update)?;
            }
        };
        Ok(SQLResult::new(updated, header, values))
    }
    fn get_schema(&mut self, table: String) -> Result<Schema, VaultError> {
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
    fn lookup_columns(cols: &[Column], names: &Vec<String>) -> Result<Vec<usize>, VaultError> {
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
    fn make_pkey(schema: &Schema, pkey: &[NamedCell]) -> Result<Row, VaultError> {
        if pkey.len() != schema.pkey.len() {
            return Err(VaultError::DatabaseError(DatabaseError::InvalidPKey));
        }
        let mut row = schema.new_row();
        for key in schema.pkey.iter() {
            let col = &schema.cols[*key];
            if let Some(idx) = pkey.iter().position(|expr| {
                expr.column == col.name && expr.value.value.get_type() == col.col_type()
            }) {
                row.value[*key] = Some(pkey[idx].value.clone());
            } else {
                return Err(VaultError::DatabaseError(DatabaseError::NotAPrimaryKey));
            }
        }
        Ok(row)
    }
    fn fill_non_pkey(
        schema: &Schema,
        updates: &Vec<NamedCell>,
        row: &mut Row,
    ) -> Result<(), VaultError> {
        for update in updates {
            if let Some(idx) = schema.cols.iter().position(|expr| {
                expr.name == update.column && expr.col_type() == update.value.value.get_type()
            }) {
                if schema.pkey.contains(&idx) {
                    return Err(VaultError::DatabaseError(DatabaseError::PrimaryKeyUpdate));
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
    fn exec_select(&mut self, mut stmt: StmtSelect) -> Result<Vec<Row>, VaultError> {
        let schema = self.get_schema(stmt.table.clone())?;
        if stmt.cols.is_empty() {
            stmt.cols = schema.cols.iter().map(|c| c.name.clone()).collect();
        }
        let indices = Self::lookup_columns(&schema.cols, &stmt.cols)?;
        match self.plan_select_query(stmt)? {
            ExecutionPlan::FullTableScan => panic!("full table scan"),
            ExecutionPlan::PointQuery(mut row) => {
                self.select(&schema, &mut row)?;
                let mut rf = Vec::with_capacity(indices.len());
                for i in indices {
                    rf.push(row.value[i].take());
                }

                Ok(vec![Row::new(rf)])
            }
            ExecutionPlan::RangeScan(range) => self.range(&schema, range),
        }
    }

    fn exec_insert(&mut self, stmt: StmtInsert) -> Result<usize, VaultError> {
        let schema = self.get_schema(stmt.table)?;
        if schema.cols.len() != stmt.vals.len() {
            return Err(VaultError::SchemaError(SchemaError::InvalidRowLength {
                expected: schema.cols.len(),
                actual: stmt.vals.len(),
            }));
        }
        let mut row = schema.new_row();
        for (i, val) in stmt.vals.into_iter().enumerate() {
            let col = &schema.cols[i];
            if val.value.get_type() != col.col_type() {
                return Err(VaultError::SchemaError(SchemaError::InvalidColType {
                    expected: col.col_type().clone(),
                    actual: val.value.get_type().clone(),
                }));
            }
            row.value[i] = Some(val);
        }
        if self.insert(&schema, &row)? {
            Ok(1)
        } else {
            Ok(0)
        }
    }

    fn exec_update(&mut self, stmt: StmtUpdate) -> Result<usize, VaultError> {
        let schema = self.get_schema(stmt.table)?;
        let mut row = Self::make_pkey(&schema, &stmt.keys)?;
        self.select(&schema, &mut row)?;
        Self::fill_non_pkey(&schema, &stmt.vals, &mut row)?;
        if self.update(&schema, &row)? {
            Ok(1)
        } else {
            Ok(0)
        }
    }
    fn exec_delete(&mut self, stmt: StmtDelete) -> Result<usize, VaultError> {
        let schema = self.get_schema(stmt.table)?;
        let row = Self::make_pkey(&schema, &stmt.keys)?;
        let deleted = self.delete(&schema, &row)?;
        if deleted { Ok(1) } else { Ok(0) }
    }
    fn exec_create_table(&mut self, stmt: StmtCreateTable) -> Result<usize, VaultError> {
        if self.get_schema(stmt.table.clone()).is_ok() {
            return Err(VaultError::DatabaseError(
                DatabaseError::TableAlreadyExists { table: stmt.table },
            ));
        }
        let mut key = "@schema_".as_bytes().to_vec();
        key.extend(stmt.table.clone().as_bytes());
        let pkeys = Self::lookup_columns(&stmt.cols, &stmt.pkeys)?;
        let schema = Schema::new(stmt.table, stmt.cols, pkeys);
        let sch = serde_json::to_string(&schema)?;

        self.kv.set(key, sch.as_bytes().to_vec())?;
        Ok(0)
    }
    fn plan_select_query(&mut self, stmt: StmtSelect) -> Result<ExecutionPlan, VaultError> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::{Parser, Stmts};
    use std::fs;
    fn parse_sql(sql: &str) -> Stmts {
        let mut lexer = Lexer::new(sql);
        let tokens = lexer.tokenize().expect("Failed to tokenize statement");
        let mut parser = Parser::new(tokens);
        parser.parse_stmt().expect("Failed to parse statement")
    }
    #[test]
    fn test_exec_select() {
        let test_file = "test_db.log";
        let _ = fs::remove_file(test_file);
        let kv = KeyValue::new(test_file).unwrap();
        let mut db = Database::new(kv);
        db.open().unwrap();

        println!("Database before creating table");
        println!("{db:?}");

        let create =
            r#"CREATE TABLE users (id int64, username string, level int64, PRIMARY KEY(id));"#;
        let stmt = parse_sql(create);
        match stmt {
            Stmts::CreateTable(s) => {
                db.exec_create_table(s).unwrap();
            }
            _ => {
                panic!("Expected Select statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after creating table");
        println!("{db:?}");

        let insert = r#"INSERT INTO users VALUES (1, "alice", 10);"#;
        let stmt = parse_sql(insert);
        match stmt {
            Stmts::Insert(s) => {
                db.exec_insert(s).unwrap();
            }
            _ => {
                panic!("Expected Insert statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after inserting alice");
        println!("{db:?}");

        let insert = r#"INSERT INTO users VALUES (2, "bob", 5);"#;
        let stmt = parse_sql(insert);
        match stmt {
            Stmts::Insert(s) => {
                db.exec_insert(s).unwrap();
            }
            _ => {
                panic!("Expected Insert statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after inserting bob");
        println!("{db:?}");

        let select = r#"SELECT id, username, level FROM users WHERE id = 1;"#;
        let stmt = parse_sql(select);
        match stmt {
            Stmts::Select(s) => {
                db.exec_select(s).unwrap();
            }
            _ => {
                panic!("Expected Select statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after selecting alice");
        println!("{db:?}");

        let delete = r#"DELETE FROM users WHERE id = 1;"#;
        let stmt = parse_sql(delete);
        match stmt {
            Stmts::Delete(s) => {
                db.exec_delete(s).unwrap();
            }
            _ => {
                panic!("Expected Delete statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after deleting alice");
        println!("{db:?}");

        let update = r#"UPDATE users SET username = "robert", level = 99 WHERE id = 2;"#;
        let stmt = parse_sql(update);
        match stmt {
            Stmts::Update(s) => {
                db.exec_update(s).unwrap();
            }
            _ => {
                panic!("Expected Update statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after updating bob");
        println!("{db:?}");

        let select = r#"SELECT id, username, level FROM users WHERE id = 2;"#;
        let stmt = parse_sql(select);
        match stmt {
            Stmts::Select(s) => {
                db.exec_select(s).unwrap();
            }
            _ => {
                panic!("Expected Select statement");
            }
        }

        db.close().unwrap();
        db.open().unwrap();

        println!("Database after selecting robert");
        println!("{db:?}");

        db.close().unwrap();
        let _ = fs::remove_file(test_file);
    }
}
