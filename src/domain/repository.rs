use std::{
    fmt::{self, Display},
    str::FromStr,
};

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, Transaction, named_params};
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
    user_id: Ulid,
    r#type: AccountType,
}

pub struct InsertTransactionDto {
    amount: f64,
    description: Option<String>,
    sender_acc_id: Ulid,
    recipient_acc_id: Ulid,
}

pub struct Repository {}

impl Repository {
    pub fn new() -> Result<Self, String> {
        let conn = Self::create_connection()?;
        Self::run_migrations(&conn)?;
        Ok(Self {})
    }

    fn create_connection() -> Result<Connection, String> {
        let path = "./buckme.sqlite3";
        let conn = Connection::open(path).map_err(|err| err.to_string())?;
        Ok(conn)
    }

    fn run_migrations(conn: &Connection) -> Result<(), String> {
        let query = include_str!("../../sql/migrations.sql");
        conn.execute_batch(query).map_err(|err| err.to_string())?;
        Ok(())
    }

    pub fn find_user_by_name(&self, name: &str) -> Result<Option<User>, String> {
        let conn = Self::create_connection()?;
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

    pub fn create_account(&self, dto: InsertAccountDto) -> Result<Account, String> {
        let conn = Self::create_connection()?;
        let id = Ulid::generate();
        let goal = match dto.r#type {
            AccountType::Savings => Some(Goal::BuckinBroke.to_string()),
            AccountType::Checking => None,
        };
        conn.execute(
            "INSERT INTO accounts (id, goal, user_id, type) VALUES (:id, :goal, :user_id, :type)",
            &[
                (":id", Some(id.to_string())),
                (":goal", goal),
                (":user_id", Some(dto.user_id.to_string())),
                (":type", Some(dto.r#type.to_string())),
            ],
        )
        .map_err(|err| err.to_string())?;
        Ok(self.find_account_by_id(id)?.unwrap())
    }

    pub fn find_account_by_id(&self, id: Ulid) -> Result<Option<Account>, String> {
        let conn = Self::create_connection()?;
        conn.query_row(
            "SELECT id, balance, goal, type FROM accounts WHERE id = (:id)",
            &[(":id", id.to_string())],
            |row| {
                let id: String = row.get(0)?;
                let id = Ulid::from_string(&id).unwrap();
                let balance: f64 = row.get(1)?;
                let goal: Option<String> = row.get(2)?;
                let r#type: String = row.get(3)?;
                let r#type = AccountType::from_str(&r#type).unwrap();
                let account = match r#type {
                    AccountType::Savings => {
                        let goal = goal.unwrap();
                        let goal = Goal::from_str(&goal).unwrap();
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

    pub fn find_accounts_by_user_id(&self, user_id: Ulid) -> Result<Vec<Account>, String> {
        let conn = Self::create_connection()?;
        let mut stmt = conn
            .prepare("SELECT id, balance, goal, type FROM accounts WHERE user_id = (:user_id)")
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map(&[(":user_id", user_id.to_string())], |row| {
                let id: String = row.get(0)?;
                let id = Ulid::from_string(&id).unwrap();
                let balance: f64 = row.get(1)?;
                let goal: Option<String> = row.get(2)?;
                let r#type: String = row.get(3)?;
                let r#type = AccountType::from_str(&r#type).unwrap();
                let account = match r#type {
                    AccountType::Savings => {
                        let goal = goal.unwrap();
                        let goal = Goal::from_str(&goal).unwrap();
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

    pub fn update_balances(&self, from_acc: Ulid, to_acc: Ulid, amount: f64) -> Result<(), String> {
        let mut conn = Self::create_connection()?;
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
}
