#[macro_use]
extern crate horme;

table! {
    foos {
        id -> Integer,
        bar_id -> Integer,
    }
}

#[derive(Associations)]
#[horme(belongs_to(Bar))]
struct Foo {
    bar_id: i32,
}

fn main() {}
