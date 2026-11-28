use std::collections::HashMap;
use std::fs::read_to_string;

#[derive(Debug)]
pub struct Store {
    accounts: HashMap<i32, f64>,
}

impl Store {
    pub fn new() -> Result<Self, String> {
        let db = read_to_string("./store.txt").map_err(|err| err.to_string())?;
        let db: HashMap<i32, f64> = db.lines().map(|line| {
            let mut parts = line.split(';');
            let account: i32 = parts.next().unwrap().parse().unwrap();
            let amount: f64 = parts.next().unwrap().parse().unwrap();
            (account, amount)
        }).collect();
        Ok(Self { accounts: db })
    }
}
