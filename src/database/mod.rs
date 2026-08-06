pub mod execute_database;
pub mod execute_statements;
pub mod execution_helpers;
pub mod planner;

use crate::key_value::KeyValue;
use crate::schema::Schema;
use crate::vault_error::VaultError;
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
}
