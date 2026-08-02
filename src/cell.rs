use crate::vault_error::{CellError, VaultError};
use serde::{Deserialize, Serialize};
use std::fmt::Display;

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub enum ValueType {
    TypeI64,
    TypeStr,
}
impl Display for ValueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValueType::TypeI64 => write!(f, "64 bit integer"),
            ValueType::TypeStr => write!(f, "string"),
        }
    }
}

#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub enum CellType {
    TypeI64(i64),
    TypeStr(String),
}
impl CellType {
    pub fn get_type(&self) -> &ValueType {
        match &self {
            Self::TypeI64(_) => &ValueType::TypeI64,
            Self::TypeStr(_) => &ValueType::TypeStr,
        }
    }
}

#[derive(PartialEq, Debug, Serialize, Deserialize, Clone)]
pub struct Cell {
    pub value: CellType,
}
impl Cell {
    pub fn new(value: CellType) -> Self {
        Self { value }
    }
    pub fn encode(&self, to_append: &mut Vec<u8>) {
        match &self.value {
            CellType::TypeI64(val) => {
                let val = val ^ (1 << 63);
                to_append.extend_from_slice(&val.to_be_bytes());
            }
            CellType::TypeStr(val) => {
                to_append.extend_from_slice(&(val.len() as u32).to_le_bytes());
                to_append.extend_from_slice(val.as_bytes());
            }
        }
    }
    pub fn decode(expected: &ValueType, data: Vec<u8>) -> Result<(Self, Vec<u8>), VaultError> {
        match expected {
            ValueType::TypeI64 => {
                if data.len() < 8 {
                    return Err(VaultError::CellError(CellError::DataShortage {
                        expected: 8,
                        actual: data.len(),
                    }));
                }
                let mut array = [0u8; 8];
                array.copy_from_slice(&data[..8]);
                let value = i64::from_be_bytes(array) ^ (1_i64 << 63);
                let val = CellType::TypeI64(value);
                let rest = data[8..].to_vec();
                Ok((Self::new(val), rest))
            }
            ValueType::TypeStr => {
                if data.len() < 4 {
                    return Err(VaultError::CellError(CellError::DataShortage {
                        expected: 4,
                        actual: data.len(),
                    }));
                }
                let size = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize;
                if data.len() < size + 4 {
                    return Err(VaultError::CellError(CellError::DataShortage {
                        expected: 4 + size,
                        actual: data.len(),
                    }));
                }
                let val = String::from_utf8(data[4..4 + size].to_vec())
                    .map_err(|_| VaultError::CellError(CellError::InvalidUTF8))?;
                let rest = data[size + 4..].to_vec();
                Ok((Cell::new(CellType::TypeStr(val)), rest))
            }
        }
    }
}
