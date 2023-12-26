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
struct User(i32, #[horme(column_name = name)] String, String);

fn main() {}
