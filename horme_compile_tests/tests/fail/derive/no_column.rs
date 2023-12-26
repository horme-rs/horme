#[macro_use]
extern crate horme;

table! {
    users {
        id -> Integer,
    }
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct UserStruct1 {
    name: String,
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct UserStruct2 {
    #[horme(column_name = name)]
    full_name: String,
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct UserTuple(#[horme(column_name = name)] String);

fn main() {}
