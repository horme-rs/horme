extern crate horme;

use horme::*;

table! {
    users {
        id -> Integer,
    }
}

#[derive(Insertable)]
#[horme(table_name = users)]
struct User {
    id: i32,
}

fn main() {
    let mut connection = PostgresConnection::establish("").unwrap();
    insert_or_ignore_into(users::table)
        .values(users::id.eq(1))
        .execute(&mut connection)
        .unwrap();
}
