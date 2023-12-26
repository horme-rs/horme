#[macro_use]
extern crate horme;

table! {
    users {
        id -> Integer,
        name -> Text,
        hair_color -> Nullable<Text>,
    }
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
enum UserEnum {}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct UserStruct;

fn main() {}
