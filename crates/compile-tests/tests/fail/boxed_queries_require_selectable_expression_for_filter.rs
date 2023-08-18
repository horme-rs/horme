extern crate horme;

use horme::*;
use horme::postgres::Postgres;

table! {
    users {
        id -> Integer,
        name -> VarChar,
    }
}

table! {
    posts {
        id -> Integer,
        title -> VarChar,
    }
}

fn main() {
    users::table.into_boxed::<Postgres>().filter(posts::title.eq("Hello"));
}
