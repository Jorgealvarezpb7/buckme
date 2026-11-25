use std::collections::HashMap;

struct Ledger {
    accounts: HashMap<i32, f64>,
}

impl Ledger {
    fn new() -> Self {
        Self {
            accounts: HashMap::new(),
        }
    }

    fn deposit(&mut self, account: i32, amount: f64) -> Result<(), String> {
        self.accounts
            .entry(account)
            .and_modify(|acc| *acc += amount)
            .or_insert(amount);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Ledger;

    #[test]
    fn succesfully_deposit_into_account() {
        let mut my_ledger = Ledger::new();
        let deposit_result = my_ledger.deposit(1, 9.99);

        assert!(deposit_result.is_ok());
        assert_eq!(my_ledger.accounts.get(&1), Some(&9.99));
    }
}
