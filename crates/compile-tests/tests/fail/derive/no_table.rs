#[macro_use]
extern crate horme;

#[derive(AsChangeset)]
struct User {
    id: i32,
    name: String,
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct UserForm {
    id: i32,
    name: String,
}

fn main() {}
