use crate::comparator::{Comparator, Range, compare};
use crate::database::Database;
use crate::database::sql_result::SQLResult;
use crate::errors::VaultError;
use crate::errors::database::DatabaseError;
use crate::errors::schema::SchemaError;
use crate::parser::sql_statements::{
    StmtCreateTable, StmtDelete, StmtInsert, StmtSelect, StmtUpdate, Stmts,
};
use crate::planner::query_planner::plan_select_query;
use crate::planner::{ExecutionPlan, QueryPlan};
use crate::table::{Row, Schema};

impl Database {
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
    fn exec_select_plan(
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
    fn exec_select_query_plan(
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
    fn exec_select(&mut self, mut stmt: StmtSelect) -> Result<Vec<Row>, VaultError> {
        let schema = self.get_schema(stmt.table.clone())?;
        if stmt.cols.is_empty() {
            stmt.cols = schema.cols.iter().map(|c| c.name.clone()).collect();
        }

        let indices = Self::lookup_columns(&schema.cols, &stmt.cols)?;
        let query_plan = plan_select_query(&schema, stmt)?;
        let rows = self.exec_select_query_plan(query_plan, &schema)?;
        Self::filter_columns(&indices, rows)
    }
    fn exec_insert(&mut self, stmt: StmtInsert) -> Result<usize, VaultError> {
        let schema = self.get_schema(stmt.table)?;
        /*if schema.cols.len() != stmt.vals.len() {
            return Err(VaultError::SchemaError(SchemaError::InvalidRowLength {
                expected: schema.cols.len(),
                actual: stmt.vals.len(),
            }));
        }*/
        let mut inserted = 0;
        for vals in stmt.vals.into_iter() {
            if schema.cols.len() != vals.len() {
                return Err(VaultError::SchemaError(SchemaError::InvalidRowLength {
                    expected: schema.cols.len(),
                    actual: vals.len(),
                }));
            }
            let mut row = schema.new_row();
            for (i, val) in vals.into_iter().enumerate() {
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
                inserted += 1;
            }
        }
        Ok(inserted)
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
        let schema = self.get_schema(stmt.table.clone())?;
        let rows = match self.plan_delete_query(stmt)? {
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
                self.range(&schema, range)?
            }
            ExecutionPlan::PointQuery(mut row) => {
                self.select(&schema, &mut row)?;
                vec![row]
            }
            ExecutionPlan::RangeScan(range) => self.range(&schema, range)?,
        };
        let mut deleted = 0;
        for row in rows {
            if self.delete(&schema, &row)? {
                deleted += 1;
            }
        }
        Ok(deleted)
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{Lexer, Parser};
    use crate::storage::KeyValue;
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
