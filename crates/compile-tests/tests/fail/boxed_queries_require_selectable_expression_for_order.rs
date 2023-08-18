extern crate horme;

use horme::postgres::Postgres;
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
        title -> VarChar,
    }
}

fn main() {
    users::table.into_boxed::<Postgres>().order(posts::title.desc());
}
