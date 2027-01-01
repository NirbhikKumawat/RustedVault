#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("Column {column} not found ")]
    ColumnNotFound { column: String },
    #[error("Table {table} already exists")]
    TableAlreadyExists { table: String },
    #[error("Primary key {pkey} shouldn't be updated")]
    PrimaryKeyUpdate { pkey: String },
}
