use crate::value_type::ValueType;
use serde::{Deserialize, Serialize};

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
