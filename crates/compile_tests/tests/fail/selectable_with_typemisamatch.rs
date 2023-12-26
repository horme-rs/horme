#![feature(diagnostic_namespace)]
extern crate horme;

use horme::prelude::*;

table! {
    users {
        id -> Integer,
        name -> Text,
    }
}

#[derive(Selectable, Queryable)]
#[horme(table_name = users)]
#[horme(check_for_backend(horme::pg::Pg))]
struct User {
    id: String,
    name: i32,
}

#[derive(Selectable, Queryable)]
#[horme(table_name = users)]
#[horme(check_for_backend(horme::pg::Pg))]
struct UserCorrect {
    id: i32,
    name: String,
}

fn main() {
    let mut conn = PgConnection::establish("...").unwrap();

    users::table
        .select(User::as_select())
        .load(&mut conn)
        .unwrap();
    users::table
        .select(UserCorrect::as_select())
        .load(&mut conn)
        .unwrap();
}
