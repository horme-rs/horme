#![cfg(all(feature = "postgres", feature = "deadpool"))]
#![allow(dead_code)]

use std::future::Future;

use diesel::{self};
use horme::diesel_async::AsyncPgConnection;
use horme::pool::deadpool::Pool;
use horme::prelude::*;

diesel::table! {
    users (id) { id -> Integer, name -> Text, }
}

#[derive(Debug, Queryable, Selectable, Identifiable, AsChangeset)]
#[diesel(table_name = users)]
struct User {
    id: i32,
    name: String,
}

type Database = Db<Pool<AsyncPgConnection>>;

// Compile PostgreSQL RETURNING, changesets, borrowed data and Send futures
// against the real upstream types without requiring a database server.
async fn returning_and_changesets(db: &mut Database, value: &str) -> Result<User> {
    let mut user: User = diesel::insert_into(users::table)
        .values(users::name.eq(value))
        .get_result(db)
        .await?;
    user.name = value.to_owned();
    (&user).save_changes(db).await
}

fn send_query(db: &mut Database) -> impl Future<Output = Result<Vec<User>>> + Send + '_ {
    users::table.select(User::as_select()).load(db)
}
