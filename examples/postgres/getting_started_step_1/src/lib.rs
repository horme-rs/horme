pub mod models;
pub mod schema;

use horme::postgres::PostgresConnection;
use horme::prelude::*;
use dotenvy::dotenv;
use std::env;

pub fn establish_connection() -> PostgresConnection {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PostgresConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}
