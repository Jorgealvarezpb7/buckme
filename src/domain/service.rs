use ulid::Ulid;

use crate::domain::model::{Account, User};

struct Service {}

impl Service {
    fn login(&self, name: String) -> Result<Option<User>, String> {
        todo!()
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
