#![feature(diagnostic_namespace)]
extern crate horme;

use horme::*;

table! {
    users {
        id -> Integer,
    }
}

table! {
    posts {
        id -> Integer,
    }
}

fn main() {
    use horme::dsl::*;
    let source = users::table.select(sum(posts::id));
    let source = users::table.select(avg(posts::id));
    let source = users::table.select(max(posts::id));
    let source = users::table.select(min(posts::id));
}
