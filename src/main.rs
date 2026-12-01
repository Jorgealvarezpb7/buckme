use std::env::{Args, args};

use crate::ledger::Ledger;
mod ledger;
mod store;

#[tokio::main]
async fn main() {
    let mut args = args();
    let args_vec = parse_args(&mut args);
    let action = Action::from_args(args_vec);
    let mut ledger = Ledger::new().unwrap();
    match action {
        Action::Deposit { account, amount } => ledger.deposit(account, amount),
        Action::Withdraw { account, amount } => ledger.withdraw(account, amount),
        Action::Transfer {
            from_account,
            to_account,
            amount,
        } => ledger.transfer((from_account, to_account), amount),
        Action::Unknown => {
            println!("Read the code");
            Ok(())
        }
    }
    .unwrap();

    println!("{:#?}", ledger);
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
    Deposit {
        account: i32,
        amount: f64,
    },
    Withdraw {
        account: i32,
        amount: f64,
    },
    Transfer {
        from_account: i32,
        to_account: i32,
        amount: f64,
    },
    Unknown,
}

impl Action {
    fn from_args(a: Vec<String>) -> Self {
        dbg!(&a);
        match a.get(1).map(|s| s.as_str()) {
            Some("deposit") | Some("d") => {
                let account: i32 = a.get(2).expect("The account is required").parse().unwrap();
                let amount: f64 = a.get(3).expect("The amount is required").parse().unwrap();
                Self::Deposit { account, amount }
            }
            Some("withdraw") | Some("w") => {
                let account: i32 = a.get(2).expect("The account is required").parse().unwrap();
                let amount: f64 = a.get(3).expect("The amount is required").parse().unwrap();
                Self::Withdraw { account, amount }
            }
            Some("transfer") | Some("t") => {
                let from_account: i32 = a.get(2).expect("The account is required").parse().unwrap();
                let to_account: i32 = a.get(3).expect("The account is required").parse().unwrap();
                let amount: f64 = a.get(4).expect("The amount is required").parse().unwrap();
                Self::Transfer {
                    from_account,
                    to_account,
                    amount,
                }
            }
            _ => Self::Unknown,
        }
    }
}
