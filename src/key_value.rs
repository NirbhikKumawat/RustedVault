use crate::entry::Entry;
use crate::log::Log;
use crate::vault_error::KeyValueError;
use crate::vault_error::VaultError;
use std::io::ErrorKind;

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
impl KeyValue {
    pub fn new(filename: &str) -> Result<Self, VaultError> {
        Ok(Self {
            log: Log::new(filename)?,
            keys: Vec::new(),
            vals: Vec::new(),
        })
    }
    pub fn open(&mut self) -> Result<(), VaultError> {
        self.log.open()?;
        self.keys.clear();
        self.vals.clear();

        self.log.rewind()?;

        loop {
            match self.log.read() {
                Ok(entry) => match self.keys.binary_search(&entry.key) {
                    Ok(index) => {
                        if entry.deleted {
                            self.keys.remove(index);
                            self.vals.remove(index);
                        } else {
                            self.vals[index] = entry.val;
                        }
                    }
                    Err(index) => {
                        self.keys.insert(index, entry.key);
                        self.vals.insert(index, entry.val);
                    }
                },
                Err(VaultError::Io(err)) if err.kind() == ErrorKind::UnexpectedEof => {
                    break;
                }
                Err(err) => {
                    return Err(err);
                }
            }
        }

        Ok(())
    }
    pub fn close(&mut self) -> Result<(), VaultError> {
        self.log.close()?;
        Ok(())
    }
    pub fn delete(&mut self, key: Vec<u8>) -> Result<(), VaultError> {
        match self.keys.binary_search(&key) {
            Ok(index) => {
                let entry = Entry::new(&self.keys[index], &self.vals[index], true);
                self.log.write(&entry)?;
                self.keys.remove(index);
                self.vals.remove(index);
                Ok(())
            }
            Err(_) => Err(VaultError::KeyValueError(KeyValueError::KeyNotFound {
                key,
            })),
        }
    }
    pub fn get(&self, key: Vec<u8>) -> Result<Vec<u8>, VaultError> {
        match self.keys.binary_search(&key) {
            Err(_) => Err(VaultError::KeyValueError(KeyValueError::KeyNotFound {
                key,
            })),
            Ok(index) => Ok(self.vals[index].clone()),
        }
    }
    pub fn set_ex(
        &mut self,
        key: Vec<u8>,
        value: Vec<u8>,
        mode: UpdateMode,
    ) -> Result<bool, VaultError> {
        let k = key.clone();
        match mode {
            UpdateMode::Insert => match self.keys.binary_search(&key) {
                Ok(_) => Ok(false),
                Err(index) => {
                    self.log.write(&Entry::new(&k, &value, false))?;
                    self.keys.insert(index, key);
                    self.vals.insert(index, value);
                    Ok(true)
                }
            },
            UpdateMode::Update => match self.keys.binary_search(&key) {
                Err(_) => Ok(false),
                Ok(index) => {
                    if self.vals[index] == value {
                        Ok(false)
                    } else {
                        self.log.write(&Entry::new(&k, &value, false))?;
                        self.vals[index] = value;
                        Ok(true)
                    }
                }
            },
            UpdateMode::Upsert => match self.keys.binary_search(&key) {
                Ok(index) => {
                    if self.vals[index] == value {
                        Ok(false)
                    } else {
                        self.log.write(&Entry::new(&k, &value, false))?;
                        self.vals[index] = value;
                        Ok(true)
                    }
                }
                Err(index) => {
                    self.log.write(&Entry::new(&k, &value, false))?;
                    self.keys.insert(index, key);
                    self.vals.insert(index, value);
                    Ok(true)
                }
            },
        }
    }
    pub fn set(&mut self, key: Vec<u8>, value: Vec<u8>) -> Result<bool, VaultError> {
        self.set_ex(key, value, UpdateMode::Upsert)
    }
    pub fn range(
        &self,
        start: Vec<u8>,
        end: Vec<u8>,
        desc: bool,
    ) -> Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), VaultError> {
        let start_idx = self.keys.binary_search(&start).unwrap_or_else(|e| e);
        let mut keys = Vec::new();
        let mut vals = Vec::new();
        for i in start_idx..self.keys.len() {
            if self.keys[i] >= end {
                break;
            }
            keys.push(self.keys[i].clone());
            vals.push(self.vals[i].clone());
        }
        if desc {
            keys.reverse();
            vals.reverse();
        }
        Ok((keys, vals))
    }
}
