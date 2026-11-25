use std::{collections::HashMap, ops::SubAssign};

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

    fn withdraw(&mut self, account: i32, amount: f64) -> Result<(), String> {
        let Some(acc_balance) = self.accounts.get_mut(&account) else {
            return Err(String::from("The account doesn't exists"));
        };
        if *acc_balance < amount {
            return Err(String::from("Insufficient funds"));
        }
        acc_balance.sub_assign(amount);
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

    #[test]
    fn succesfully_withdraw_from_account() {
        let mut my_ledger = Ledger::new();
        my_ledger.deposit(2, 100.00).unwrap();
        let withdraw_result = my_ledger.withdraw(2, 49.99);

        assert!(withdraw_result.is_ok());
        assert_eq!(my_ledger.accounts.get(&2), Some(&50.01));
    }
}
