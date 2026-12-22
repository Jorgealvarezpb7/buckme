use std::{
    fmt::{self, Display},
    str::FromStr,
    sync::Arc,
};

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, Transaction, named_params};
use tokio::sync::Mutex;
use ulid::Ulid;

use crate::domain::model::{Account, Goal, User};

pub enum AccountType {
    Savings,
    Checking,
}

impl Display for AccountType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccountType::Savings => write!(f, "savings"),
            AccountType::Checking => write!(f, "checking"),
        }
    }
}

impl FromStr for AccountType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "savings" => Ok(AccountType::Savings),
            "checking" => Ok(AccountType::Checking),
            _ => Err(format!(
                "The provided {s} string doesn't match a valid account type"
            )),
        }
    }
}

pub struct InsertAccountDto {
    pub user_id: Ulid,
    pub r#type: AccountType,
}

pub struct InsertTransactionDto {
    amount: f64,
    description: Option<String>,
    sender_acc_id: Ulid,
    recipient_acc_id: Ulid,
}

pub struct Repository {
    conn: Arc<Mutex<Connection>>,
}

impl Repository {
    pub async fn new() -> Result<Self, String> {
        let conn = Self::create_connection()?;
        let conn = Arc::new(Mutex::new(conn));
        let repo = Self { conn };
        repo.run_migrations().await?;
        Ok(repo)
    }

    pub async fn new_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|err| err.to_string())?;
        let conn = Arc::new(Mutex::new(conn));
        let repo = Self { conn };
        repo.run_migrations().await?;
        Ok(repo)
    }

    fn create_connection() -> Result<Connection, String> {
        let path = "./buckme.sqlite3";
        let conn = Connection::open(path).map_err(|err| err.to_string())?;
        Ok(conn)
    }

    async fn run_migrations(&self) -> Result<(), String> {
        let query = include_str!("../../sql/migrations.sql");
        let conn = self.conn.lock().await;
        conn.execute_batch(query).map_err(|err| err.to_string())?;
        Ok(())
    }

    pub async fn find_user_by_name(&self, name: &str) -> Result<Option<User>, String> {
        let conn = self.conn.lock().await;
        conn.query_row(
            "SELECT id, name FROM users WHERE name = (:name)",
            &[(":name", name)],
            |row| {
                let id: String = row.get_unwrap(0);
                let id = Ulid::from_string(&id).unwrap();
                Ok(Some(User {
                    id,
                    name: row.get_unwrap(1),
                }))
            },
        )
        .map_err(|err| err.to_string())
    }

    pub async fn create_account(&self, dto: InsertAccountDto) -> Result<Account, String> {
        let conn = self.conn.lock().await;
        let id = Ulid::generate();

        conn.execute(
            "INSERT INTO accounts (id, user_id, type) VALUES (:id, :user_id, :type)",
            &[
                (":id", Some(id.to_string())),
                (":user_id", Some(dto.user_id.to_string())),
                (":type", Some(dto.r#type.to_string())),
            ],
        )
        .map_err(|err| err.to_string())?;
        Ok(self.find_account_by_id(id).await?.unwrap())
    }

    pub async fn find_account_by_id(&self, id: Ulid) -> Result<Option<Account>, String> {
        let conn = self.conn.lock().await;
        conn.query_row(
            "SELECT id, balance, type FROM accounts WHERE id = (:id)",
            &[(":id", id.to_string())],
            |row| {
                let id: String = row.get(0)?;
                let id = Ulid::from_string(&id).unwrap();
                let balance: f64 = row.get(1)?;
                let r#type: String = row.get(2)?;
                let r#type = AccountType::from_str(&r#type).unwrap();
                let account = match r#type {
                    AccountType::Savings => {
                        let goal = Goal::from_balance(balance);
                        Account::Savings { id, balance, goal }
                    }
                    AccountType::Checking => Account::Checking { id, balance },
                };
                Ok(account)
            },
        )
        .optional()
        .map_err(|err| err.to_string())
    }

    pub async fn find_accounts_by_user_id(&self, user_id: Ulid) -> Result<Vec<Account>, String> {
        let conn = self.conn.lock().await;
        let mut stmt = conn
            .prepare("SELECT id, balance, type FROM accounts WHERE user_id = (:user_id)")
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map(&[(":user_id", user_id.to_string())], |row| {
                let id: String = row.get(0)?;
                let id = Ulid::from_string(&id).unwrap();
                let balance: f64 = row.get(1)?;
                let r#type: String = row.get(2)?;
                let r#type = AccountType::from_str(&r#type).unwrap();
                let account = match r#type {
                    AccountType::Savings => {
                        let goal = Goal::from_balance(balance);
                        Account::Savings { id, balance, goal }
                    }
                    AccountType::Checking => Account::Checking { id, balance },
                };
                Ok(account)
            })
            .map_err(|err| err.to_string())?;

        rows.collect::<Result<Vec<Account>, _>>()
            .map_err(|err| err.to_string())
    }

    pub async fn find_siblings_accounts(&self, account_id: Ulid) -> Result<Vec<Account>, String> {
        let conn = self.conn.lock().await;
        let mut stmt = conn
            .prepare(
                "SELECT id, balance, type FROM accounts WHERE user_id =
                (SELECT user_id FROM accounts WHERE id = :id)",
            )
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map(&[(":id", account_id.to_string())], |row| {
                let id: String = row.get(0)?;
                let id = Ulid::from_string(&id).unwrap();
                let balance: f64 = row.get(1)?;
                let r#type: String = row.get(2)?;
                let r#type = AccountType::from_str(&r#type).unwrap();
                let account = match r#type {
                    AccountType::Savings => {
                        let goal = Goal::from_balance(balance);
                        Account::Savings { id, balance, goal }
                    }
                    AccountType::Checking => Account::Checking { id, balance },
                };
                Ok(account)
            })
            .map_err(|err| err.to_string())?;

        rows.collect::<Result<Vec<Account>, _>>()
            .map_err(|err| err.to_string())
    }

    pub async fn update_balances(
        &self,
        from_acc: Ulid,
        to_acc: Ulid,
        amount: f64,
    ) -> Result<(), String> {
        let mut conn = self.conn.lock().await;
        let tx = conn.transaction().map_err(|err| err.to_string())?;
        let rows_updated = tx.execute("UPDATE accounts SET balance = balance -:amount WHERE id = :id AND balance >= :amount",
            named_params! {":amount": amount, ":id": from_acc.to_string()})
        .map_err(|err| err.to_string())?;
        if rows_updated != 1 {
            tx.rollback().map_err(|err| err.to_string())?;
            return Err(format!(
                "The balance in the account {from_acc} is insufficient to make the transfer"
            ));
        }

        let rows_updated = tx
            .execute(
                "UPDATE accounts SET balance = balance + :amount WHERE id = :id",
                named_params! {":amount": amount, ":id": to_acc.to_string()},
            )
            .map_err(|err| err.to_string())?;
        if rows_updated != 1 {
            tx.rollback().map_err(|err| err.to_string())?;
            return Err(format!(
                "The balance in the account {to_acc} was not updated"
            ));
        }
        Self::insert_transaction(
            &tx,
            InsertTransactionDto {
                amount,
                description: None,
                sender_acc_id: from_acc,
                recipient_acc_id: to_acc,
            },
        )?;
        tx.commit().map_err(|err| err.to_string())?;
        Ok(())
    }

    fn insert_transaction(tx: &Transaction, dto: InsertTransactionDto) -> Result<Ulid, String> {
        let id = Ulid::generate();
        tx.execute(
            "INSERT INTO transactions (id, amount, description, effective_at, sender_acc_id, recipient_acc_id)
            VALUES (:id, :amount, :description, :effective_at, :sender_acc_id, :recipient_acc_id)",
            named_params! {
                ":id": id.to_string(),
                ":amount": dto.amount,
                ":description": dto.description,
                ":effective_at": Utc::now().timestamp(),
                ":sender_acc_id": dto.sender_acc_id.to_string(),
                ":recipient_acc_id": dto.recipient_acc_id.to_string(),
            },
        )
        .map_err(|err| err.to_string())?;
        Ok(id)
    }

    pub async fn deposit_into_account(&self, account_id: Ulid, amount: f64) -> Result<(), String> {
        let conn = self.conn.lock().await;
        let row_updated = conn
            .execute(
                "UPDATE accounts SET balance = balance + :amount WHERE id = :account_id",
                named_params! {":amount": amount, ":account_id": account_id.to_string()},
            )
            .map_err(|err| err.to_string())?;

        if row_updated != 1 {
            return Err(format!(
                "The balance in the account {account_id} was not updated. Deposit failed"
            ));
        }
        Ok(())
    }
}
