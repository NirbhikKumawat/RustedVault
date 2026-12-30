# Rusted Vault
A lightweight,high performance relational database engine written entirely from scratch in Rust.



## Supported Operations
### Create Table
```sql
CREATE TABLE users (id int64, username string, level int64, PRIMARY KEY(id));
```
### Insert into Table
```sql
INSERT INTO users VALUES (1, "alice", 10);
```
### Select from Table
```sql
SELECT id, username, level FROM users WHERE id = 1;
SELECT id, username, level FROM users WHERE username = "alice";
```
### Update Table
```sql
UPDATE users SET username = "robert", level = 99 WHERE id = 2;
```
### Delete from Table
```sql
DELETE FROM users WHERE id = 1;
```
### Show Columns of the Table
```sql
SHOW COLUMNS FROM users;
```

## Build and Run
```bash
git clone https://github.com/NirbhikKumawat/RustedVault.git
cd RustedVault
cargo build --release
cargo run --release
```
## Acknowledgements

* **Trial of Code Database Series** ([trialofcode.org/database](https://trialofcode.org/database/)) — provided the initial structural concepts and foundational design before transitioning to a custom Rust execution engine.
---
Made by [NirbhikTheNice](https://github.com/NirbhikKumawat)
