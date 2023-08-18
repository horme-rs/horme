use horme::prelude::*;

#[derive(Queryable, Selectable)]
#[horme(table_name = crate::schema::posts)]
#[horme(check_for_backend(horme::postgres::Postgres))]
pub struct Post {
    pub id: i32,
    pub title: String,
    pub body: String,
    pub published: bool,
}
