use crate::cell::{Cell, ValueType};
use crate::vault_error::{EncodingError, SchemaError, VaultError};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Clone)]
pub struct Row {
    pub(crate) value: Vec<Option<Cell>>,
}
impl Row {
    pub fn new(value: Vec<Option<Cell>>) -> Self {
        Self { value }
    }
}
#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub struct Column {
    pub(crate) name: String,
    col_type: ValueType,
}

impl Column {
    pub fn new(name: String, col_type: ValueType) -> Self {
        Self { name, col_type }
    }
    pub fn col_type(&self) -> &ValueType {
        &self.col_type
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Schema {
    table: String,
    pub(crate) cols: Vec<Column>,
    pub(crate) pkey: Vec<usize>,
}
impl Schema {
    pub fn new(table: String, cols: Vec<Column>, pkey: Vec<usize>) -> Self {
        Self { table, cols, pkey }
    }
    pub fn new_row(&self) -> Row {
        let value = (0..self.cols.len()).map(|_| None).collect();
        Row { value }
    }
}

impl Row {
    fn check_row_length(&self, schema: &Schema) -> Result<(), VaultError> {
        if self.value.len() != schema.cols.len() {
            return Err(VaultError::SchemaError(SchemaError::InvalidRowLength {
                actual: self.value.len(),
                expected: schema.cols.len(),
            }));
        }
        Ok(())
    }
    fn validate_type(i: usize, val: &Cell, schema: &Schema) -> Result<(), VaultError> {
        if val.value.get_type() != &schema.cols[i].col_type {
            Err(VaultError::SchemaError(SchemaError::InvalidColType {
                actual: val.value.get_type().clone(),
                expected: schema.cols[i].col_type.clone(),
            }))
        } else {
            Ok(())
        }
    }
    pub fn encode_key(&self, schema: &Schema) -> Result<Vec<u8>, VaultError> {
        let mut key = schema.table.as_bytes().to_vec();
        key.push(0x00);
        self.check_row_length(schema)?;
        for (i, opt_val) in self.value.iter().enumerate() {
            if schema.pkey.contains(&i) {
                let val = opt_val
                    .as_ref()
                    .ok_or(VaultError::EncodingError(EncodingError::MissingCellData))?;
                Self::validate_type(i, val, schema)?;
                val.encode(&mut key);
            }
        }
        Ok(key)
    }
    pub fn encode_key_prefix(
        schema: &Schema,
        prefix: Vec<Cell>,
        positive: bool,
    ) -> Result<Vec<u8>, VaultError> {
        let mut buffer = schema.table.as_bytes().to_vec();
        buffer.push(0x00);
        for cell in prefix {
            cell.encode(&mut buffer);
        }
        if positive {
            let mut i = buffer.len() - 1;
            loop {
                if buffer[i] == 0xff {
                    buffer.pop();
                    if i == 0 {
                        break;
                    }
                    i -= 1;
                } else {
                    buffer[i] += 1;
                    break;
                }
            }
        }
        Ok(buffer)
    }
    pub fn encode_value(&self, schema: &Schema) -> Result<Vec<u8>, VaultError> {
        let mut value = Vec::new();
        self.check_row_length(schema)?;
        for (i, opt_val) in self.value.iter().enumerate() {
            let val = opt_val
                .as_ref()
                .ok_or(VaultError::EncodingError(EncodingError::MissingCellData))?;
            if val.value.get_type() != &schema.cols[i].col_type {
                return Err(VaultError::SchemaError(SchemaError::InvalidColType {
                    actual: val.value.get_type().clone(),
                    expected: schema.cols[i].col_type.clone(),
                }));
            }
            if !schema.pkey.contains(&i) {
                val.encode(&mut value);
            }
        }
        Ok(value)
    }
    pub fn decode_key(&mut self, schema: &Schema, mut key: Vec<u8>) -> Result<(), VaultError> {
        self.check_row_length(schema)?;

        let prefix = schema.table.as_bytes();
        if !key.starts_with(prefix) || key.get(prefix.len()) != Some(&0x00) {
            return Err(VaultError::SchemaError(SchemaError::InvalidKey));
        }

        key = key[schema.table.len() + 1..].to_vec();
        for (i, val) in schema.cols.iter().enumerate() {
            if schema.pkey.contains(&i) {
                let (decoded, left) = Cell::decode(val.col_type(), key)?;
                self.value[i] = Some(decoded);
                key = left;
            }
        }
        if !key.is_empty() {
            return Err(VaultError::EncodingError(EncodingError::TrailingKeyGarbage));
        }

        Ok(())
    }
    pub fn decode_value(&mut self, schema: &Schema, mut value: Vec<u8>) -> Result<(), VaultError> {
        self.check_row_length(schema)?;
        for (i, col) in schema.cols.iter().enumerate() {
            if !schema.pkey.contains(&i) {
                let (decoded, left) = Cell::decode(col.col_type(), value)?;
                self.value[i] = Some(decoded);
                value = left;
            }
        }
        if !value.is_empty() {
            return Err(VaultError::EncodingError(
                EncodingError::TrailingValueGarbage,
            ));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CellType;

    fn mock_schema() -> Schema {
        Schema {
            table: "users".to_string(),
            cols: vec![
                Column {
                    name: "id".to_string(),
                    col_type: ValueType::TypeI64,
                },
                Column {
                    name: "username".to_string(),
                    col_type: ValueType::TypeStr,
                },
                Column {
                    name: "age".to_string(),
                    col_type: ValueType::TypeI64,
                },
            ],
            pkey: vec![0],
        }
    }

    #[test]
    fn test_row_encode_decode() {
        let schema = mock_schema();
        let mut orig_row = schema.new_row();

        orig_row.value[0] = Some(Cell::new(CellType::TypeI64(100)));
        orig_row.value[1] = Some(Cell::new(CellType::TypeStr("Alice".to_string())));
        orig_row.value[2] = Some(Cell::new(CellType::TypeI64(25)));

        let encoded_key = orig_row.encode_key(&schema).unwrap();
        let encoded_value = orig_row.encode_value(&schema).unwrap();

        assert_eq!(encoded_key[0..6], *"users\0".as_bytes());
        assert_eq!(encoded_key.len(), 6 + 8);

        let mut decoded_row = schema.new_row();
        decoded_row.decode_key(&schema, encoded_key).unwrap();
        decoded_row.decode_value(&schema, encoded_value).unwrap();

        assert!(decoded_row.value[0].is_some(), "PK should be populated");
        assert!(
            decoded_row.value[1].is_some(),
            "Value col 1 should be populated"
        );
        assert!(
            decoded_row.value[2].is_some(),
            "Value col 2 should be populated"
        );

        assert_eq!(decoded_row.value[0], orig_row.value[0]);
        assert_eq!(decoded_row.value[1], orig_row.value[1]);
        assert_eq!(decoded_row.value[2], orig_row.value[2]);
    }
}
