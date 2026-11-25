use std::env::{Args, args};
mod ledger;

fn main() {
    let mut args = args();
    let args_vec = parse_args(&mut args);
    let action = Action::from_args(args_vec);
    println!("{:?}", action);
}

fn parse_args(args: &mut Args) -> Vec<String> {
    let mut all_args = Vec::new();
    while let Some(arg) = args.next() {
        all_args.push(arg);
    }
    all_args
}

#[derive(Debug)]
enum Action {
    Deposit,
    Withdraw,
    Transfer,
    Unknown,
}

impl Action {
    fn from_args(a: Vec<String>) -> Self {
        match a.get(1).map(|s| s.as_str()) {
            Some("deposit") | Some("d") => Self::Deposit,
            Some("withdraw") | Some("w") => Self::Withdraw,
            Some("transfer") | Some("t") => Self::Transfer,
            _ => Self::Unknown,
        }
    }
}
