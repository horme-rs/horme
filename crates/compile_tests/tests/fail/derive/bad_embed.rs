#[macro_use]
extern crate horme;

table! {
    users (id) {
        id -> Integer,
        name -> Text,
    }
}

#[derive(Insertable)]
struct User {
    id: i32,
    #[horme(embed = true)]
    name: String,
}

fn main() {}
