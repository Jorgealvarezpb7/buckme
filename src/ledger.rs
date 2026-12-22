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

    pub fn deposit(&mut self, acc_id: i32, amount: f64) -> Result<(), String> {
        if let Some(balance) = self.store.get_account_balance(acc_id) {
            self.store.set_account_balace(acc_id, balance + amount)?;
            return Ok(());
        }
        self.store.create_account(acc_id)?;
        self.deposit(acc_id, amount)
    }

    pub fn withdraw(&mut self, acc_id: i32, amount: f64) -> Result<(), String> {
        let Some(balance) = self.store.get_account_balance(acc_id) else {
            return Err(String::from("The account doesn't exists"));
        };
        if balance < amount {
            return Err(String::from("Insufficient funds"));
        }
        self.store.set_account_balace(acc_id, balance - amount)?;
        Ok(())
    }

    pub fn transfer(&mut self, acc_ids: (i32, i32), amount: f64) -> Result<(), String> {
        let (from_acc, to_acc) = acc_ids;

        if self.store.get_account_balance(to_acc).is_none() {
            return Err(String::from("The account doesn't exists"));
        }

        self.withdraw(from_acc, amount)?;
        self.deposit(to_acc, amount)?;
        Ok(())
    }
}

// #[cfg(test)]
// mod tests {
//     use super::Ledger;
// 
//     #[test]
//     fn succesfully_deposit_into_account() {
//         let mut my_ledger = Ledger::new().unwrap();
//         let deposit_result = my_ledger.deposit(1, 9.99);
// 
//         assert!(deposit_result.is_ok());
//         assert_eq!(my_ledger.store.get_account_balance(1), Some(9.99));
//     }
// 
//     #[test]
//     fn succesfully_withdraw_from_account() {
//         let mut my_ledger = Ledger::new().unwrap();
//         my_ledger.deposit(2, 100.00).unwrap();
//         let withdraw_result = my_ledger.withdraw(2, 49.99);
// 
//         assert!(withdraw_result.is_ok());
//         assert_eq!(my_ledger.store.get_account_balance(2), Some(50.01));
//     }
// 
//     #[test]
//     fn succesfully_transfer_from_an_account() {
//         let mut my_ledger = Ledger::new().unwrap();
//         my_ledger.deposit(3, 250.).unwrap();
//         my_ledger.deposit(4, 0.).unwrap();
//         my_ledger.transfer((3, 4), 125.).unwrap();
// 
//         assert_eq!(my_ledger.store.get_account_balance(3), Some(125.));
//         assert_eq!(my_ledger.store.get_account_balance(4), Some(125.));
//     }
// }
