pub mod execution;
pub mod helpers;
pub mod planner;
pub mod transaction;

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
