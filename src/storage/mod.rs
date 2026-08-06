pub mod entry;
pub mod key_value;
pub mod log;

use std::fs::File;

pub enum UpdateMode {
    Insert,
    Update,
    Upsert,
}
#[derive(Debug)]
pub struct KeyValue {
    log: Log,
    keys: Vec<Vec<u8>>,
    vals: Vec<Vec<u8>>,
}

#[derive(Debug)]
pub struct Entry {
    pub key: Vec<u8>,
    pub val: Vec<u8>,
    pub deleted: bool,
}

#[derive(Debug)]
pub struct Log {
    filename: String,
    file: File,
}
