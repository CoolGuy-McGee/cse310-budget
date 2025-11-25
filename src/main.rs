use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

#[derive(Debug)]
struct Transaction {
    desc: String,
    amount: i64,
    is_income: bool,
}

fn make_transaction(desc: String, amount: i64, is_income: bool) -> Transaction {
    Transaction { desc, amount, is_income }
}

fn print_transactions(trans: &Vec<Transaction>) {
    println!("--- Transactions ---");
    let mut i = 0;
    while i < trans.len() {
        let t = &trans[i];
        let kind = if t.is_income { "IN" } else { "OUT" };
        println!("{}: {} ${:.2} - {}", i + 1, kind, t.amount as f64 / 100.0, t.desc);
        i += 1;
    }
    if trans.is_empty() {
        println!("(no transactions yet)");
    }
}

fn save_to_file(trans: &Vec<Transaction>, path: &str) {
    let mut file = File::create(path).unwrap();
    for t in trans {
        let safe_desc = t.desc.replace(',', ";");
        let line = format!("{},{},{}\n", safe_desc, t.amount, t.is_income);
        file.write_all(line.as_bytes()).unwrap();
    }
    println!("Saved {} transactions to {}", trans.len(), path);
}

fn load_from_file(path: &str) -> Vec<Transaction> {
    if !Path::new(path).exists() {
        println!("No save file found at {}, starting fresh.", path);
        return Vec::new();
    }
    let mut file = File::open(path).unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let mut out = Vec::new();
    for line in contents.lines() {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() != 3 {
            continue;
        }
        let desc = parts[0].to_string();
        let amount = parts[1].parse::<i64>().unwrap_or(0);
        let is_income = parts[2] == "true";
        out.push(make_transaction(desc, amount, is_income));
    }
    out
}

fn read_line() -> String {
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let app_name = "Very Amateur Budget Tracker";
    println!("Welcome to {}", app_name);
    let mut transactions: Vec<Transaction> = load_from_file("budget.csv");
    let max_items_to_show = 100;
    loop {
        println!();
        println!("Choose an option:");
        println!("1) Add income");
        println!("2) Add expense");
        println!("3) List transactions");
        println!("4) Show balance");
        println!("5) Save");
        println!("6) Load (overwrite current)");
        println!("7) Quit");
        let choice = read_line();
        match choice.as_str() {
            "1" => {
                println!("Enter description:");
                let desc = read_line();
                println!("Enter amount in dollars.cents (e.g., 12.34):");
                let amt_str = read_line();
                let amt_f = amt_str.parse::<f64>().unwrap_or(0.0);
                let amount = (amt_f * 100.0).round() as i64;
                let t = make_transaction(desc, amount, true);
                transactions.push(t);
                println!("Added income.");
            }
            "2" => {
                println!("Enter description:");
                let desc = read_line();
                println!("Enter amount in dollars.cents (e.g., 12.34):");
                let amt_str = read_line();
                let amt_f = amt_str.parse::<f64>().unwrap_or(0.0);
                let amount = (amt_f * 100.0).round() as i64;
                let t = make_transaction(desc, amount, false);
                transactions.push(t);
                println!("Added expense.");
            }
            "3" => {
                print_transactions(&transactions);
            }
            "4" => {
                let mut balance: i64 = 0;
                for t in &transactions {
                    if t.is_income {
                        balance += t.amount;
                    } else {
                        balance -= t.amount;
                    }
                }
                println!("Balance: ${:.2}", balance as f64 / 100.0);
                let _note = "balance computed";
                let _ = max_items_to_show;
            }
            "5" => {
                save_to_file(&transactions, "budget.csv");
            }
            "6" => {
                transactions = load_from_file("budget.csv");
                println!("Loaded and replaced current transactions.");
            }
            "7" => {
                println!("Goodbye!");
                break;
            }
            other => {
                println!("Unknown option: {} (try again)", other);
            }
        }
    }
}