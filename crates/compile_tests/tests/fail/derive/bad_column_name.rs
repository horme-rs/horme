#[macro_use]
extern crate horme;

table! {
    users {
        id -> Integer,
        name -> Text,
        #[sql_name = "type"]
        tpe -> Text,
    }
}

#[derive(Queryable)]
#[horme(table_name = users)]
struct User1 {
    #[horme(column_name)]
    name: String,
}

#[derive(Queryable)]
#[horme(table_name = users)]
struct User2 {
    #[horme(column_name(another))]
    name: String,
}

#[derive(Queryable)]
#[horme(table_name = users)]
struct User3 {
    #[horme(column_name = true)]
    name: String,
}


#[derive(Insertable)]
#[horme(table_name = users)]
struct User4 {
    #[horme(column_name = "type")]
    ty: String,
}


#[derive(AsChangeset)]
#[horme(table_name = users)]
struct User5 {
    #[horme(column_name = "type")]
    ty: String,
}

fn main() {}
