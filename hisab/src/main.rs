//  This project is basically the revision of ch1 to ch6 from the rust book
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Category {
    Food,
    Travel,
    Rent,
    Other,
}

#[derive(Debug)]
struct Expense {
    id: u32,
    amount: f64,
    category: Category,
    note: String,
}

#[derive(Debug, PartialEq)]
enum Command {
    Add {
        amount: f64,
        category: Category,
        note: String,
    },
    List {
        filter: Option<Category>,
    },
    Total {
        filter: Option<Category>,
    },
    Delete {
        id: u32,
    },
    Help,
    Exit,
    Unknown,
}

impl Expense {
    fn new(id: u32, amount: f64, category: Category, note: String) -> Expense {
        Expense {
            id,
            amount,
            category,
            note,
        }
    }
}

struct Store {
    expenses: Vec<Expense>,
    next_id: u32,
}

impl Store {
    fn new() -> Store {
        Store {
            expenses: Vec::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, amount: f64, category: Category, note: String) -> u32 {
        let id = self.next_id;
        let expense = Expense::new(id, amount, category, note);
        self.expenses.push(expense);
        self.next_id += 1;
        id
    }

    fn total(&self, filter: Option<Category>) -> f64 {
        let mut sum = 0.0;
        for e in &self.expenses {
            if filter.is_none() || filter == Some(e.category) {
                sum += e.amount;
            }
        }
        sum
    }

    fn delete(&mut self, id: u32) -> bool {
        let mut found: Option<usize> = None;
        for (i, e) in self.expenses.iter().enumerate() {
            if e.id == id {
                found = Some(i);
                break;
            }
        }

        match found {
            Some(i) => {
                self.expenses.remove(i);
                true
            }
            None => false,
        }
    }
}

// parse category
fn parse_category(word: &str) -> Option<Category> {
    match word {
        "food" => Some(Category::Food),
        "travel" => Some(Category::Travel),
        "rent" => Some(Category::Rent),
        "other" => Some(Category::Other),
        _ => None,
    }
}

// parse command

fn parse_command(input: &str) -> Command {
    let mut parts = input.trim().split_whitespace();

    match parts.next() {
        Some("add") => {
            let amount_str = parts.next();
            let category_str = parts.next();

            match (amount_str, category_str) {
                (Some(a_str), Some(c_str)) => {
                    match (a_str.parse::<f64>().ok(), parse_category(c_str)) {
                        (Some(amount), Some(category)) => {
                            let mut note = String::new();
                            for word in parts {
                                if !note.is_empty() {
                                    note.push(' ');
                                }
                                note.push_str(word);
                            }
                            Command::Add {
                                amount,
                                category,
                                note,
                            }
                        }
                        _ => Command::Unknown,
                    }
                }
                _ => Command::Unknown,
            }
        }

        Some("list") => match parts.next() {
            None => Command::List { filter: None },
            Some(word) => match parse_category(word) {
                Some(category) => Command::List {
                    filter: Some(category),
                },
                None => Command::Unknown,
            },
        },

        Some("total") => match parts.next() {
            None => Command::Total { filter: None },
            Some(word) => match parse_category(word) {
                Some(category) => Command::Total {
                    filter: Some(category),
                },
                None => Command::Unknown,
            },
        },

        Some("delete") => match parts.next() {
            Some(id_str) => match id_str.parse::<u32>().ok() {
                Some(id) => Command::Delete { id },
                None => Command::Unknown,
            },
            None => Command::Unknown,
        },
        Some("help") => Command::Help,
        Some("exit") => Command::Exit,
        _ => Command::Unknown,
    }
}

fn main() {
    let mut store = Store::new();
    println!("Hisab - type help");

    loop {
        print!("> ");
        let _ = io::stdout().flush();

        let mut input = String::new();
        let n = io::stdin().read_line(&mut input).unwrap_or(0);
        if n == 0 {
            break;
        }
        if input.trim().is_empty() {
            continue;
        }

        match parse_command(&input) {
            Command::Add {
                amount,
                category,
                note,
            } => {
                let id = store.add(amount, category, note);
                println!("Added #{}", id);
            }
            Command::List { filter } => {
                for e in &store.expenses {
                    if filter.is_none() || filter == Some(e.category) {
                        println!("#{}  {:.2}  {:?}  {}", e.id, e.amount, e.category, e.note);
                    }
                }
            }

            Command::Total { filter } => {
                let sum = store.total(filter);
                println!("Total: {:.2}", sum);
            }
            Command::Delete { id } => {
                if store.delete(id) {
                    println!("Deleted #{}", id);
                } else {
                    println!("Not found #{}", id);
                }
            }
            Command::Help => {
                println!("add <amount> <category> <note>");
                println!("list [category]");
                println!("total [category]");
                println!("delete <id>");
                println!("help");
                println!("exit");
            }
            Command::Exit => {
                println!("Bye");
                break;
            }
            Command::Unknown => {
                println!("Unknown command, type help");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_category_food() {
        assert_eq!(parse_category("food"), Some(Category::Food));
    }

    #[test]
    fn parse_category_invalid() {
        assert_eq!(parse_category("xyz"), None);
    }

    #[test]
    fn parse_add_full() {
        assert_eq!(
            parse_command("add 250 food lunch"),
            Command::Add {
                amount: 250.0,
                category: Category::Food,
                note: "lunch".to_string()
            }
        );
    }

    #[test]
    fn parse_add_multiword_note() {
        assert_eq!(
            parse_command("add 1200 travel metro to office"),
            Command::Add {
                amount: 1200.0,
                category: Category::Travel,
                note: "metro  to office".to_string()
            }
        );
    }

    #[test]
    fn parse_add_bad_amount_is_unknown() {
        assert_eq!(parse_command("add abc food lunch"), Command::Unknown);
    }

    #[test]
    fn parse_add_missing_parts_is_unknown() {
        assert_eq!(parse_command("add 250 food"), Command::Unknown);
        assert_eq!(parse_command("add"), Command::Unknown);
    }

    #[test]
    fn parse_list_no_filter() {
        assert_eq!(parse_command("list"), Command::List { filter: None });
    }

    #[test]
    fn parse_list_with_filter() {
        assert_eq!(
            parse_command("list food"),
            Command::List {
                filter: Some(Category::Food)
            }
        );
    }

    #[test]
    fn parse_list_bad_filter_is_unknown() {
        assert_eq!(parse_command("list xyz"), Command::Unknown);
    }

    #[test]
    fn parse_total_and_delete() {
        assert_eq!(
            parse_command("total travel"),
            Command::Total {
                filter: Some(Category::Travel),
            }
        );
        assert_eq!(parse_command("delete 2"), Command::Delete { id: 2 });
        assert_eq!(parse_command("delete abc"), Command::Unknown);
    }

    #[test]
    fn parse_help_exit_unknown_empty() {
        assert_eq!(parse_command("help"), Command::Help);
        assert_eq!(parse_command("exit"), Command::Exit);
        assert_eq!(parse_command("hello"), Command::Unknown);
        assert_eq!(parse_command(""), Command::Unknown);
    }
    #[test]
    fn expense_new_stores_fields() {
        let e = Expense::new(1, 250.0, Category::Food, "lunch".to_string());
        assert_eq!(e.id, 1);
        assert_eq!(e.amount, 250.0);
        assert_eq!(e.category, Category::Food);
        assert_eq!(e.note, "lunch");
    }

    #[test]
    fn store_add_assigns_ids() {
        let mut store = Store::new();
        let id1 = store.add(250.0, Category::Food, "lunch".to_string());
        let id2 = store.add(100.0, Category::Travel, "metro".to_string());
        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(store.expenses.len(), 2);
    }

    #[test]
    fn store_total_with_and_without_filter() {
        let mut store = Store::new();
        store.add(250.0, Category::Food, "lunch".to_string());
        store.add(1200.0, Category::Travel, "metro".to_string());
        assert_eq!(store.total(None), 1450.0);
        assert_eq!(store.total(Some(Category::Food)), 250.0);
    }

    #[test]
    fn store_delete() {
        let mut store = Store::new();
        store.add(250.0, Category::Food, "lunch".to_string());
        assert_eq!(store.delete(1), true);
        assert_eq!(store.delete(1), false);
        assert_eq!(store.total(None), 0.0);
    }
}
