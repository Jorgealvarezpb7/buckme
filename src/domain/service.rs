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

    fn transfer(&self, from_acc: Ulid, to_acc: Ulid) -> Result<(), String> {
        todo!()
    }
}
