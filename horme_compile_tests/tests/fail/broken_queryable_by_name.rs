#![feature(diagnostic_namespace)]
extern crate horme;

use horme::prelude::*;

table! {
    users {
        id -> Integer,
        name -> VarChar,
    }
}

#[derive(QueryableByName)]
#[horme(table_name = users)]
#[horme(check_for_backend(horme::pg::Pg))]
struct User {
    id: String,
    name: i32,
}

#[derive(QueryableByName)]
#[horme(check_for_backend(horme::pg::Pg))]
struct User2 {
    #[horme(sql_type = horme::sql_types::Integer)]
    id: String,
    #[horme(sql_type = horme::sql_types::Text)]
    name: i32,
}

fn main() {
    let conn = &mut PgConnection::establish("…").unwrap();


    let s = horme::sql_query("…").load::<User>(conn);
}
