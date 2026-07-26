use crate::key_value::{KeyValue, UpdateMode};
use crate::row::{Row, Schema};
use crate::vault_error::VaultError;

pub struct Database {
    kv: KeyValue,
}
impl Database {
    pub fn new(kv: KeyValue) -> Self {
        Self { kv }
    }
    pub fn open(&mut self) -> Result<(), VaultError> {
        self.kv.open()
    }
    pub fn close(&mut self) -> Result<(), VaultError> {
        self.kv.close()
    }
    pub fn select(&self, schema: &Schema, row: &mut Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let val = self.kv.get(key)?;
        row.decode_value(schema, val)?;
        Ok(true)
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
}
