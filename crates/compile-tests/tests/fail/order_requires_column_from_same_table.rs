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
    let source = users::table.order(posts::id);
}
