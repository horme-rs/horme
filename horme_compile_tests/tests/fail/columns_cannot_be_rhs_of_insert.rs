extern crate horme;

use horme::pg::PgConnection;
use horme::*;

table! {
    users {
        id -> Integer,
        name -> Text,
        hair_color -> Text,
    }
}

fn main() {
    use self::users::dsl::*;
    let mut conn = PgConnection::establish("").unwrap();

    insert_into(users)
        .values(&name.eq(hair_color))
        .execute(&mut conn)
        .unwrap();
}
