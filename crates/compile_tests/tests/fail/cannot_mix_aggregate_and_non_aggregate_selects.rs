extern crate horme;

use horme::dsl::count_star;
use horme::sql_types::{Integer, Nullable};
use horme::*;

table! {
    users {
        id -> Integer,
        nullable_int_col -> Nullable<Integer>,
    }
}

sql_function!(fn f(x: Nullable<Integer>, y: Nullable<Integer>) -> Nullable<Integer>);

fn main() {
    use self::users::dsl::*;
    use horme::dsl::max;

    let source = users.select((id, count_star()));

    let source = users.select(nullable_int_col + max(nullable_int_col));

    let source = users.select(f(nullable_int_col, max(nullable_int_col)));
}
