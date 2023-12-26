#[macro_use]
extern crate horme;

table! {
    users {
        id -> Integer,
        group_id -> Integer,
    }
}

table! {
    users_ {
        id -> Integer,
        group_id -> Integer,
    }
}

table! {
    groups {
        id -> Integer,
    }
}

struct Group {
    id: i32,
}

#[derive(AsChangeset)]
#[horme(table_name = users, table_name = users_)]
struct User1 {
    id: i32,
    group_id: i32,
}

#[derive(Associations)]
#[horme(belongs_to(Group))]
#[horme(table_name = users, table_name = users_)]
struct User2 {
    id: i32,
    group_id: i32,
}

#[derive(Identifiable)]
#[horme(table_name = users, table_name = users_)]
struct User3 {
    id: i32,
    group_id: i32,
}

#[derive(Selectable)]
#[horme(table_name = users)]
#[horme(table_name = users_)]
struct User4 {
    id: i32,
    group_id: i32,
}

#[derive(Queryable)]
#[horme(table_name = users, table_name = users_)]
struct User5 {
    id: i32,
    group_id: i32,
}

#[derive(Insertable)]
#[horme(table_name = users)]
#[horme(table_name = users_)]
struct User6 {
    id: i32,
    group_id: i32,
}

#[derive(Insertable)]
#[horme(table_name = users, table_name = users_)]
struct User7 {
    id: i32,
    group_id: i32,
}

fn main() {}
