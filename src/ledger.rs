use std::{
    collections::HashMap,
    ops::{AddAssign, SubAssign},
};

use crate::store::Store;

#[derive(Debug)]
pub struct Ledger {
    store: Store,
}

impl Ledger {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            store: Store::new()?,
        })
    }

    pub fn deposit(&mut self, account: i32, amount: f64) -> Result<(), String> {
        self.accounts
            .entry(account)
            .and_modify(|acc| *acc += amount)
            .or_insert(amount);
        Ok(())
    }

    pub fn withdraw(&mut self, account: i32, amount: f64) -> Result<(), String> {
        let Some(acc_balance) = self.accounts.get_mut(&account) else {
            return Err(String::from("The account doesn't exists"));
        };
        if *acc_balance < amount {
            return Err(String::from("Insufficient funds"));
        }
        acc_balance.sub_assign(amount);
        Ok(())
    }

    pub fn transfer(&mut self, account: (i32, i32), amount: f64) -> Result<(), String> {
        let (from_acc, to_acc) = account;

        if self.accounts.get(&to_acc).is_none() {
            return Err(String::from("The account doesn't exists"));
        };

        {
            let Some(from_acc_bal) = self.accounts.get_mut(&from_acc) else {
                return Err(String::from("The account doesn't exists"));
            };

            if *from_acc_bal < amount {
                return Err(String::from("Insufficient funds"));
            }

            from_acc_bal.sub_assign(amount);
        }

        let to_acc_bal = self.accounts.get_mut(&to_acc).expect(
            "This should never fail because the existance of the account was tested earlier",
        );

        to_acc_bal.add_assign(amount);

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

    #[test]
    fn succesfully_transfer_from_an_account() {
        let mut my_ledger = Ledger::new();
        my_ledger.deposit(3, 250.).unwrap();
        my_ledger.deposit(4, 0.).unwrap();
        my_ledger.transfer((3, 4), 125.).unwrap();

        assert_eq!(my_ledger.accounts.get(&3), Some(&125.));
        assert_eq!(my_ledger.accounts.get(&4), Some(&125.));
    }
}
