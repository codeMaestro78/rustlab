//  This is where we are going to create the mini redis
// #[derive(Serialize, Deserialize)] is a macro.
// It auto-generates code that converts your struct to JSON and back.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug)]
enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
    Key,
    Exit,
}
#[derive(Serialize, Deserialize)]
struct Store {
    map: HashMap<String, String>,
}

impl Store {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn load() -> Self {
        //  if file doesn't exist , this is the first run , Start empty.

        if !Path::new("miniredis.json").exists() {
            return Self::new();
        }

        match fs::read_to_string("miniredis.json") {
            Ok(json) => match serde_json::from_str::<HashMap<String, String>>(&json) {
                Ok(map) => Self { map },
                Err(_) => {
                    // File is corrupted. Don't crash, start empty but warn.
                    println!("WARN: miniredis.json is corrupted, starting empty");
                    Self::new()
                }
            },
            Err(_) => Self::new(),
        }
    }

    fn save(&self) -> Result<(), String> {
        let json = serde_json::to_string(&self.map).map_err(|e| e.to_string())?;

        fs::write("miniredis.json", json).map_err(|e| e.to_string())?;

        Ok(())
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
            Command::Key => self.map.keys().cloned().collect::<Vec<String>>().join(" "),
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

        "KEYS" => Ok(Command::Key),

        "EXIT" | "QUIT" => Ok(Command::Exit),
        _ => Err(format!("unknown command: {}", cmd_word)),
    }
}

use std::io::{self, Write};

fn main() {
    let mut store = Store::load();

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
                if let Err(e) = store.save() {
                    println!("ERR failed to save: {}", e);
                }
                println!("BYE");
                break;
            }
            Ok(cmd) => println!("{}", store.exucute(cmd)),
            Err(e) => println!("ERR {}", e),
        }
    }
}
