use horme::prelude::*;

#[derive(Queryable, Selectable)]
#[horme(table_name = crate::schema::posts)]
pub struct Post {
    pub id: i32,
    pub title: String,
    pub body: String,
    pub published: bool,
}
