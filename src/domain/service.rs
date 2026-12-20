use ulid::Ulid;

use crate::domain::{
    model::{Account, User},
    repository::Repository,
};

pub struct Service {
    repo: Repository,
}

impl Service {
    pub fn new() -> Result<Self, String> {
        let repo = Repository::new()?;
        Ok(Self { repo })
    }

    pub fn login(&self, name: &str) -> Result<Option<User>, String> {
        self.repo.find_user_by_name(name)
    }

    pub fn get_user_accounts(&self, user_id: Ulid) -> Result<Vec<Account>, String> {
        let accounts = self.repo.find_accounts_by_user_id(user_id)?;
        if accounts.is_empty() {
            return Err(String::from("User has no accounts"));
        }
        Ok(accounts)
    }

    pub fn get_account_by_id(&self, id: Ulid) -> Result<Option<Account>, String> {
        self.repo.find_account_by_id(id)
    }

    pub fn transfer(&self, from_acc: Ulid, to_acc: Ulid, amount: f64) -> Result<(), String> {
        if amount <= 0.50 {
            return Err(String::from("The amount must be higher than 0.50"));
        }

        if from_acc == to_acc {
            return Err(String::from(
                "The account that sends can't be the same as the recipient account",
            ));
        }

        let Some(from_account) = self.get_account_by_id(from_acc)? else {
            return Err(String::from("The sender account doesn't exist"));
        };

        if self.get_account_by_id(to_acc)?.is_none() {
            return Err(String::from("The recipient account doesn't exist"));
        };

        if !from_account.is_checking() {
            return Err(String::from(
                "The sender account can't be a savings account",
            ));
        }

        if from_account.balance() >= amount {
            self.repo.update_balances(from_acc, to_acc, amount)?;
            return Ok(());
        }

        Err(String::from(
            "The sender does not have suffiecient funds to make the transfer",
        ))
    }
}
