#[macro_use]
extern crate horme;

struct Bar;

#[derive(Associations)]
#[horme(belongs_to(Bar))]
struct Foo1 {}

#[derive(Associations)]
#[horme(belongs_to(Bar, foreign_key = bar_id))]
struct Foo2 {}

#[derive(Associations)]
#[horme(belongs_to(Bar))]
struct Baz1 {
    #[horme(column_name = baz_id)]
    bar_id: i32,
}

#[derive(Associations)]
#[horme(belongs_to(Bar, foreign_key = bar_id))]
struct Baz2 {
    #[horme(column_name = baz_id)]
    bar_id: i32,
}

fn main() {}
