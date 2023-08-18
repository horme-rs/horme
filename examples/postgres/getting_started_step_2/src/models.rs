use crate::schema::posts;
use horme::prelude::*;

#[derive(Queryable, Selectable)]
#[horme(table_name = posts)]
#[horme(check_for_backend(horme::postgres::Postgres))]
pub struct Post {
    pub id: i32,
    pub title: String,
    pub body: String,
    pub published: bool,
}

#[derive(Insertable)]
#[horme(table_name = posts)]
pub struct NewPost<'a> {
    pub title: &'a str,
    pub body: &'a str,
}
