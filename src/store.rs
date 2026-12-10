use std::collections::HashMap;
use std::fs::{read_to_string, write};

#[derive(Debug)]
pub struct Store {
    accounts: HashMap<i32, f64>,
}

impl Store {
    pub fn new() -> Result<Self, String> {
        let db = read_to_string("./store.txt").map_err(|err| err.to_string())?;
        let db: HashMap<i32, f64> = db
            .lines()
            .map(|line| {
                let mut parts = line.split(';');
                let account: i32 = parts.next().unwrap().parse().unwrap();
                let amount: f64 = parts.next().unwrap().parse().unwrap();
                (account, amount)
            })
            .collect();
        Ok(Self { accounts: db })
    }

    fn save(&self) -> Result<(), String> {
        let accs: Vec<String> = self
            .accounts
            .iter()
            .map(|(acc, balance)| format!("{acc};{balance}"))
            .collect();
        let content = accs.join("\n");
        write("store.txt", content).map_err(|err| err.to_string())?;
        Ok(())
    }

    pub fn get_account_balance(&self, acc_id: i32) -> Option<f64> {
        let Some(acc_balance) = self.accounts.get(&acc_id) else {
            return None;
        };
        Some(*acc_balance)
    }

    pub fn set_account_balace(&mut self, acc_id: i32, amount: f64) -> Result<(), String> {
        let Some(acc_balance) = self.accounts.get_mut(&acc_id) else {
            return Err(String::from("The account doesn't exists"));
        };
        *acc_balance = amount;
        self.save()?;
        Ok(())
    }

    pub fn create_account(&mut self, acc_id: i32) -> Result<(), String> {
        if self.get_account_balance(acc_id).is_none() {
            self.accounts.insert(acc_id, 0.);
            self.save()?;
            return Ok(());
        }
        return Err(String::from("The account already exists"));
    }
}
