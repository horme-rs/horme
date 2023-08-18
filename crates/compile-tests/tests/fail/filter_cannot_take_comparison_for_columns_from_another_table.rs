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

allow_tables_to_appear_in_same_query!(users, posts);

#[derive(Queryable)]
struct User {
    id: i32,
    name: String,
}

fn main() {
    let mut conn = PostgresConnection::establish("").unwrap();

    let _ = users::table.filter(posts::id.eq(1))
        .load::<User>(&mut conn);

    let _ = users::table
        .into_boxed::<Postgres>()
        .filter(posts::id.eq(1));

    let _ = users::table.filter(posts::id.eq(1))
        .into_boxed::<Postgres>();
        // FIXME: It'd be great if this mentioned `AppearsInFromClause` instead...

    let _ = users::table.filter(users::name.eq(posts::title))
        .load::<User>(&mut conn);
        //~^ ERROR AppearsInFromClause

    let _ = users::table.into_boxed::<Postgres>()
        .filter(users::name.eq(posts::title));

    let _ = users::table
        .filter(users::name.eq(posts::title))
        .into_boxed::<Postgres>();
        // FIXME: It'd be great if this mentioned `AppearsInFromClause` instead...
}
