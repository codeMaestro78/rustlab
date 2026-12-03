//  This is where we are going to create the mini redis

use std::collections::HashMap;

#[derive(Debug)]
enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
    Exit,
}

struct Store {
    map: HashMap<String, String>,
}

impl Store {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn exucute(&mut self, cmd: Command) -> String {
        match cmd {
            Command::Set { key, value } => {
                self.map.insert(key, value);
                "OK".to_string()
            }
            Command::Get { key } => self.map.get(&key).cloned().unwrap_or("(nil)".to_string()),
            Command::Del { key } => {
                if self.map.remove(&key).is_some() {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            Command::Exit => "BYE".to_string(),
        }
    }
}
fn parse(line: &str) -> Result<Command, String> {
    let mut parts = line.split_whitespace();

    let cmd_word = parts.next().ok_or("empty command".to_string())?;
    match cmd_word.to_uppercase().as_str() {
        "SET" => {
            let key = parts.next().ok_or("SET needs key")?.to_string();
            let value = parts.next().ok_or("SET needs value")?.to_string();
            Ok(Command::Set { key, value })
        }

        "GET" => {
            let key = parts.next().ok_or("GET needs key")?.to_string();
            Ok(Command::Get { key })
        }

        "DEL" => {
            let key = parts.next().ok_or("DEL needs key")?.to_string();
            Ok(Command::Del { key })
        }

        "EXIT" | "QUIT" => Ok(Command::Exit),
        _ => Err(format!("unknown command: {}", cmd_word)),
    }
}

use std::io::{self, Write};

fn main() {
    let mut store = Store::new();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap() == 0 {
            break;
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match parse(line) {
            Ok(Command::Exit) => {
                println!("BYE");
                break;
            }
            Ok(cmd) => println!("{}", store.exucute(cmd)),
            Err(e) => println!("ERR {}", e),
        }
    }
}
