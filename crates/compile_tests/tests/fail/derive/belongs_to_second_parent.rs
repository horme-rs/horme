#[macro_use]
extern crate horme;

table! {
    bar (id) {
        id -> Integer,
    }
}

table! {
    foo (bar_id) {
        bar_id -> Integer,
    }
}

#[derive(Identifiable)]
#[horme(table_name = bar)]
struct Bar {
    id: i32,
}

#[derive(Identifiable)]
#[horme(table_name = bar)]
struct Baz {
    id: i32,
}

#[derive(Associations)]
#[horme(belongs_to(Bar, Baz))]
#[horme(table_name = foo)]
struct Foo {
    bar_id: i32,
}

fn main() {}
