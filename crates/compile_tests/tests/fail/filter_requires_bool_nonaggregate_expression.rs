extern crate horme;

use horme::*;

table! {
    users {
        id -> Integer,
        name -> VarChar,
    }
}

fn main() {
    use horme::dsl::sum;

    let _ = users::table.filter(users::name);
    let _ = users::table.filter(sum(users::id).eq(1));
}
