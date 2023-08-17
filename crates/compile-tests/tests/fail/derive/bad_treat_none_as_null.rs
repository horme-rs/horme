#[macro_use]
extern crate horme;

table! {
    users {
        id -> Integer,
        name -> Text,
    }
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
#[horme(treat_none_as_null("true"))]
struct UserForm1 {
    id: i32,
    name: String,
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
#[horme(treat_none_as_null)]
struct UserForm2 {
    id: i32,
    name: String,
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
#[horme(treat_none_as_null = "foo")]
struct UserForm3 {
    id: i32,
    name: String,
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct UserForm4 {
    id: i32,
    #[horme(treat_none_as_null = true)]
    name: String,
}

fn main() {}
