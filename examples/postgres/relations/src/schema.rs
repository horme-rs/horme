// @generated automatically by Horme CLI.

horme::table! {
    authors (id) {
        id -> Int4,
        name -> Varchar,
    }
}

horme::table! {
    books (id) {
        id -> Int4,
        title -> Varchar,
    }
}

horme::table! {
    books_authors (book_id, author_id) {
        book_id -> Int4,
        author_id -> Int4,
    }
}

horme::table! {
    pages (id) {
        id -> Int4,
        page_number -> Int4,
        content -> Text,
        book_id -> Int4,
    }
}

horme::joinable!(books_authors -> authors (author_id));
horme::joinable!(books_authors -> books (book_id));
horme::joinable!(pages -> books (book_id));

horme::allow_tables_to_appear_in_same_query!(authors, books, books_authors, pages,);
