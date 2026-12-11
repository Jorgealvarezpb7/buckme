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

    fn get_user_accounts(&self, id: Ulid) -> Vec<Account> {
        todo!()
    }

    fn get_account_by_id(&self, id: Ulid) -> Option<Account> {
        todo!()
    }

    fn transfer(&self, from_acc: Ulid, to_acc: Ulid) -> Result<(), String> {
        todo!()
    }
}
