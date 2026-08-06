use crate::comparator::{Comparator, Range};
use crate::database::Database;
use crate::key_value::UpdateMode;
use crate::row::Row;
use crate::schema::Schema;
use crate::vault_error::VaultError;

impl Database {
    pub(super) fn select(&self, schema: &Schema, row: &mut Row) -> Result<(), VaultError> {
        let key = row.encode_key(schema)?;
        let val = self.kv.get(key.clone())?;
        row.decode_key(schema, key)?;
        row.decode_value(schema, val)?;
        Ok(())
    }
    pub(super) fn insert(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let value = row.encode_value(schema)?;
        self.kv.set_ex(key, value, UpdateMode::Insert)
    }
    pub(super) fn update(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let value = row.encode_value(schema)?;
        self.kv.set_ex(key, value, UpdateMode::Update)
    }
    pub(super) fn upsert(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        let value = row.encode_value(schema)?;
        self.kv.set_ex(key, value, UpdateMode::Upsert)
    }
    pub(super) fn delete(&mut self, schema: &Schema, row: &Row) -> Result<bool, VaultError> {
        let key = row.encode_key(schema)?;
        self.kv.delete(key)?;
        Ok(true)
    }
    pub(super) fn range(&self, schema: &Schema, range: Range) -> Result<Vec<Row>, VaultError> {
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
}
