use horme::prelude::*;

use crate::schema::{authors, books, books_authors, pages};

#[derive(Queryable, Selectable, Identifiable, PartialEq, Debug, Clone)]
#[horme(table_name = authors)]
pub struct Author {
    pub id: i32,
    pub name: String,
}

#[derive(Identifiable, Selectable, Queryable, Associations, Debug, Clone)]
#[horme(belongs_to(Book))]
#[horme(belongs_to(Author))]
#[horme(table_name = books_authors)]
#[horme(primary_key(book_id, author_id))]
pub struct BookAuthor {
    pub book_id: i32,
    pub author_id: i32,
}

#[derive(Queryable, Identifiable, Selectable, Debug, PartialEq, Clone)]
#[horme(table_name = books)]
pub struct Book {
    pub id: i32,
    pub title: String,
}

#[derive(Queryable, Selectable, Identifiable, Associations, Debug, PartialEq)]
#[horme(belongs_to(Book))]
#[horme(table_name = pages)]
pub struct Page {
    pub id: i32,
    pub page_number: i32,
    pub content: String,
    pub book_id: i32,
}
