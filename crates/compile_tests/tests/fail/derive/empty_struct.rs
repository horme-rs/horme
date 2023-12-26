#[macro_use]
extern crate horme;

table! {
    users {
        id -> Integer,
    }
}

#[derive(AsChangeset)]
#[horme(table_name = users)]
struct User1;

#[derive(Identifiable)]
#[horme(table_name = users)]
struct User2;

#[derive(Insertable)]
#[horme(table_name = users)]
struct User3;

#[derive(Queryable)]
struct User4;

#[derive(QueryableByName)]
struct User5;

#[derive(Selectable)]
struct User6;

#[derive(Associations)]
#[horme(table_name = users)]
struct User7;

fn main() {}
