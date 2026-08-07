use crate::table::{CellType, Column, ValueType};
use std::fmt::Display;

impl CellType {
    pub fn get_type(&self) -> &ValueType {
        match &self {
            Self::TypeI64(_) => &ValueType::TypeI64,
            Self::TypeStr(_) => &ValueType::TypeStr,
        }
    }
}

impl Display for ValueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValueType::TypeI64 => write!(f, "64 bit integer"),
            ValueType::TypeStr => write!(f, "string"),
        }
    }
}

impl Column {
    pub fn new(name: String, col_type: ValueType) -> Self {
        Self { name, col_type }
    }
    pub fn col_type(&self) -> &ValueType {
        &self.col_type
    }
}
