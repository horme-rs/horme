extern crate horme;
use horme::prelude::*;

horme::table! {
    users(id) {
        id -> Integer,
        name -> Nullable<Text>,
    }
}

#[derive(Selectable)]
#[horme(table_name = users)]
struct User {
    id: i32,
    name: Option<String>,
    #[horme(
        select_expression = users::name.is_null(),
        select_expression_type = horme::dsl::IsNull<users::name>
    )]
    name_is_null: bool,
    #[horme(
        select_expression = (users::name, users::id),
        select_expression_type = (users::name, users::id)
    )]
    name_and_id: (Option<String>, i32),
    non_existing: String,
    #[horme(
        select_expression = users::non_existing,
        select_expression_type = users::non_existing
    )]
    non_existing_with_annotation: String,
    #[horme(
        select_expression = (users::id, users::non_existing),
        select_expression_type = (users::id, users::non_existing)
    )]
    non_existing_in_tuple: (i32, String),
    #[horme(
        select_expression = (users::id + 45),
        select_expression_type = users::id,
    )]
    no_tuple: i32,
}

#[derive(Selectable)]
#[horme(table_name = users)]
#[horme(check_for_backend(horme::pg::Pg))]
struct User1<'a> {
    name: &'a str,
}

fn main() {}
