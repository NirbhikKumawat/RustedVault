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
