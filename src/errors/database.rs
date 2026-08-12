#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("Column {column} not found ")]
    ColumnNotFound { column: String },
    #[error("Table {table} already exists")]
    TableAlreadyExists { table: String },
    #[error("Invalid number of primary keys")]
    InvalidPKey,
    #[error("Not a primary key")]
    NotAPrimaryKey,
    #[error("Primary key shouldn't be updated")]
    PrimaryKeyUpdate,
}
