use rusqlite::Connection;
use ulid::Ulid;

use crate::domain::model::User;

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
}
