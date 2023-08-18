extern crate horme;

use horme::*;
use horme::postgres::PostgresConnection;

table! {
    users {
        id -> Integer,
        name -> Text,
        hair_color -> Text,
    }
}

fn main() {
    use self::users::dsl::*;
    let mut conn = PostgresConnection::establish("").unwrap();

    insert_into(users)
        .values(&name.eq(1));
}
