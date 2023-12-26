extern crate horme;

use horme::deserialize::Queryable;
use horme::sqlite::SqliteConnection;
use horme::*;

table! {
    users {
        id -> Integer,
        name -> VarChar,
    }
}

#[derive(Queryable)]
pub struct User {
    id: i32,
    name: String,
}

#[derive(Insertable)]
#[horme(table_name = users)]
pub struct NewUser(#[horme(column_name = name)] String);

fn main() {
    let mut connection = SqliteConnection::establish(":memory:").unwrap();

    insert_into(users::table)
        .values(&NewUser("Hello".into()))
        .get_result::<User>(&mut connection);

    insert_into(users::table)
        .values(&NewUser("Hello".into()))
        .returning(users::name)
        .get_result::<String>(&mut connection);
}
