extern crate horme;

use horme::*;

table! {
    users {
        id -> Integer,
    }
}

fn main() {
    let mut conn = SqliteConnection::establish(":memory:").unwrap();
    update(users::table)
        .execute(&mut conn);
}
