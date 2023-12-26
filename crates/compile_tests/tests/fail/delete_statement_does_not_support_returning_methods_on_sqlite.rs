extern crate horme;

use horme::*;

table! {
    users {
        id -> Integer,
        name -> VarChar,
    }
}

fn main() {
    use self::users::dsl::*;
    let mut connection = SqliteConnection::establish(":memory:").unwrap();

    delete(users.filter(name.eq("Bill")))
        .get_result(&mut connection);

    delete(users.filter(name.eq("Bill")))
        .returning(name)
        .get_result(&mut connection);
}
