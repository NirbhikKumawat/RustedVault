pub mod execution;
pub mod helpers;
pub mod planner;
pub mod sql_result;
pub mod transaction;

use crate::errors::VaultError;
use crate::storage::KeyValue;
use crate::table::Schema;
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
