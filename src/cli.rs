use crate::database::Database;
use crate::database::sql_result::SQLResult;
use crate::parser::{Lexer, Parser};
use crate::table::CellType;
use comfy_table::Table;
use comfy_table::presets::UTF8_FULL;
use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

fn render_sql_result(result: SQLResult) {
    if result.header.is_empty() {
        println!("Query OK, {} row(s) affected.", result.updated);
        return;
    }
    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(result.header);

    for row in result.values {
        let mut table_row = Vec::new();
        for opt_cell in row.value {
            match opt_cell {
                Some(cell) => {
                    let display_str = match cell.value {
                        CellType::TypeI64(i) => i.to_string(),
                        CellType::TypeStr(s) => s.clone(),
                    };
                    table_row.push(display_str);
                }
                None => {
                    table_row.push(String::from("NULL"));
                }
            }
        }
        table.add_row(table_row);
    }
    println!("{}", table);
}

fn execute_and_print(db: &mut Database, sql: &str) {
    let mut lexer = Lexer::new(sql);
    let tokens = match lexer.tokenize() {
        Ok(t) => t,
        Err(e) => {
            println!("{e:?}");
            return;
        }
    };
    let mut parser = Parser::new(tokens);
    let stmt = match parser.parse_stmt() {
        Ok(stmt) => stmt,
        Err(e) => {
            println!("{e:?}");
            return;
        }
    };

    match db.exec_sql(stmt) {
        Ok(result) => {
            render_sql_result(result);
        }
        Err(e) => {
            println!("{e:?}");
        }
    }
}

pub fn run_cli(db: &mut Database) {
    db.open().unwrap();
    println!("Welcome to RustedVault. Type 'exit' to quit.");
    let mut rl = DefaultEditor::new().unwrap();
    let mut query_buffer = String::new();
    loop {
        let prompt = if query_buffer.is_empty() {
            "vault> "
        } else {
            " ...>"
        };
        let readline = rl.readline(prompt);

        match readline {
            Ok(line) => {
                let trimmed = line.trim();
                if query_buffer.is_empty() && trimmed.eq_ignore_ascii_case("exit") {
                    break;
                }
                if trimmed.is_empty() {
                    continue;
                }

                query_buffer.push_str(trimmed);
                query_buffer.push(' ');
                if query_buffer.trim().ends_with(';') {
                    let query = query_buffer.trim().to_string();
                    let _ = rl.add_history_entry(query.as_str());

                    execute_and_print(db, &query);

                    query_buffer.clear();
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                query_buffer.clear();
            }
            Err(ReadlineError::Eof) => {
                break;
            }
            Err(err) => {
                println!("Error reading input: {:?}", err);
                break;
            }
        }
    }
    db.close().unwrap();
}
