#[macro_use]
extern crate horme;

#[derive(Queryable)]
#[horme(what = true)]
struct User1 {
    id: i32,
}

#[derive(Queryable)]
struct User2 {
    #[horme(what = true)]
    id: i32,
}

fn main() {}
