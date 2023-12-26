#[macro_use]
extern crate horme;

struct Bar;

table! {
    foo {
        id -> Integer,
    }
}

#[derive(Associations)]
#[horme(belongs_to(Bar))]
#[horme(table_name = foo)]
struct Foo1 {
    bar_id: i32,
}

#[derive(Associations)]
#[horme(belongs_to(Bar, foreign_key = bar_id))]
#[horme(table_name = foo)]
struct Foo2 {
    bar_id: i32,
}

#[derive(Associations)]
#[horme(belongs_to(Bar))]
#[horme(table_name = foo)]
struct Foo3 {
    #[horme(column_name = bar_id)]
    baz_id: i32,
}

#[derive(Associations)]
#[horme(belongs_to(Bar, foreign_key = bar_id))]
#[horme(table_name = foo)]
struct Foo4 {
    #[horme(column_name = bar_id)]
    baz_id: i32,
}

fn main() {}
