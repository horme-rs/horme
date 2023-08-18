extern crate horme;

use horme::postgres::Postgres;
use horme::*;

table! {
    users {
        id -> Integer,
    }
}

fn main() {
    let mut connection = SqliteConnection::establish("").unwrap();
    users::table.into_boxed::<Postgres>().load::<(i32,)>(&mut connection);
}
