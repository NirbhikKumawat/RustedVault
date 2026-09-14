use RustedVault::cli::run_cli;
use RustedVault::database::Database;
use RustedVault::storage::KeyValue;

fn main() {
    let mut db = Database::new(KeyValue::new("vault.log.db").unwrap());
    db.open().unwrap();
    run_cli(&mut db);
}
