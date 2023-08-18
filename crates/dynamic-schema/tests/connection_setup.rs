#[cfg(feature = "postgres")]
pub fn create_user_table(conn: &mut horme::PostgresConnection) {
    use horme::*;

    horme::sql_query("CREATE TABLE IF NOT EXISTS users (id Serial PRIMARY KEY, name TEXT NOT NULL DEFAULT '', hair_color TEXT)")
        .execute(conn)
        .unwrap();
}

#[cfg(feature = "sqlite")]
pub fn create_user_table(conn: &mut horme::SqliteConnection) {
    use horme::*;

    horme::sql_query("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL DEFAULT '', hair_color TEXT)")
        .execute(conn)
        .unwrap();
}

#[cfg(feature = "mysql")]
pub fn create_user_table(conn: &mut horme::MysqlConnection) {
    use horme::*;

    horme::sql_query("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY AUTO_INCREMENT, name TEXT NOT NULL, hair_color TEXT)")
        .execute(conn)
        .unwrap();
    horme::sql_query("DELETE FROM users")
        .execute(conn)
        .unwrap();
}

#[cfg(feature = "sqlite")]
pub fn establish_connection() -> horme::SqliteConnection {
    use horme::*;

    SqliteConnection::establish(":memory:").unwrap()
}

#[cfg(feature = "postgres")]
pub fn establish_connection() -> horme::PostgresConnection {
    use horme::*;

    let mut conn = PostgresConnection::establish(
        &dotenvy::var("DATABASE_URL")
            .or_else(|_| dotenvy::var("PG_DATABASE_URL"))
            .expect("Set either `DATABASE_URL` or `PG_DATABASE_URL`"),
    )
    .unwrap();

    conn.begin_test_transaction().unwrap();
    conn
}

#[cfg(feature = "mysql")]
pub fn establish_connection() -> horme::MysqlConnection {
    use horme::*;

    let mut conn = MysqlConnection::establish(
        &dotenvy::var("DATABASE_URL")
            .or_else(|_| dotenvy::var("MYSQL_DATABASE_URL"))
            .expect("Set either `DATABASE_URL` or `MYSQL_DATABASE_URL`"),
    )
    .unwrap();

    conn.begin_test_transaction().unwrap();

    conn
}
