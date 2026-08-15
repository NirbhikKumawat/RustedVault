use crate::table::Row;

pub struct SQLResult {
    pub(crate) updated: usize,
    pub(crate) header: Vec<String>,
    pub(crate) values: Vec<Row>,
}
impl SQLResult {
    pub fn new(updated: usize, header: Vec<String>, values: Vec<Row>) -> Self {
        Self {
            updated,
            header,
            values,
        }
    }
}
