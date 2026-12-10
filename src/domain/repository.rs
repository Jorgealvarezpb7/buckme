use rusqlite::Connection;

pub struct Repository {
    conn: Connection,
}

impl Repository {
    pub fn new() -> Result<Self, String> {
        let path = "./buckme.sqlite3";
        let conn = Connection::open(path).map_err(|err| err.to_string())?;
        Self::run_migrations(&conn)?;
        Ok(Self { conn })
    }

    fn run_migrations(conn: &Connection) -> Result<(), String> {
        let query = include_str!("../../sql/migrations.sql");
        conn.execute_batch(query).map_err(|err| err.to_string())?;
        Ok(())
    }
}
