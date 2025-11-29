# CSE310-budget

A simple budget ledger CLI app written in Rust.

## Instructions for Build and Use

### Build
1. Install Rust via rustup: open PowerShell and run `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` or visit https://rustup.rs.
2. Open the project folder in VS Code (the folder containing Cargo.toml).
3. In the integrated terminal run: `cargo build --release` (or `cargo build` for debug).

Instructions for using the software:

1. From the project root in the terminal run: `cargo run`
2. Follow the on-screen menu to add income/expenses, list transactions, show balance, save, or load.
3. Saved data is stored in `budget.csv` in the project root.

## Development Environment 

* OS: Windows 10/11 (project tested on Windows paths)
* Rust toolchain: stable (install via rustup)
* Cargo: included with rustup
* Editor: Visual Studio Code
* Recommended extensions: rust-analyzer, CodeLLDB (optional for debugging)

## Useful Websites to Learn More

I found these websites useful in developing this software:

* [W3 Schools](https://www.w3schools.com/rust/index.php)
* [Tutorials Point](https://www.tutorialspoint.com/rust/index.htm)
* [Rust Org](https://rust-lang.org/)

## Future Work

The following items I plan to fix, improve, and/or add to this project in the future:

* [ ] Implement edit/delete transaction commands in menu
* [ ] Add basic encryption option in menu for saved data
* [ ] Replace plain CSV save/load with proper CSV crate and robust parsing