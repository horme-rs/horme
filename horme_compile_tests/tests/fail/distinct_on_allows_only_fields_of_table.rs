#![feature(diagnostic_namespace)]
extern crate horme;

use horme::*;

table! {
    users {
        id -> Integer,
        name -> VarChar,
    }
}

table! {
    posts {
        id -> Integer,
        name -> Text,
        content -> Text,
    }
}

fn main() {
    let mut connection = PgConnection::establish("postgres://foo").unwrap();

    users::table.distinct_on(posts::id).get_results(&mut connection);

    posts::table.distinct_on((posts::name, users::name)).get_result(&mut connection);
}
