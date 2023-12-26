#[macro_use]
extern crate horme;

table! {
    foo {
        id -> Integer,
    }
}

#[derive(Identifiable)]
#[horme(table_name = foo)]
struct Foo1 {}

#[derive(Identifiable)]
#[horme(table_name = foo)]
struct Foo2 {
    #[horme(column_name = foo)]
    id: i32,
}

#[derive(Identifiable)]
#[horme(primary_key(bar))]
#[horme(table_name = foo)]
struct Foo3 {}

#[derive(Identifiable)]
#[horme(primary_key(baz))]
#[horme(table_name = foo)]
struct Foo4 {
    #[horme(column_name = bar)]
    baz: i32,
}

#[derive(Identifiable)]
#[horme(primary_key(foo, bar))]
#[horme(table_name = foo)]
struct Foo5 {
    foo: i32,
}

#[derive(Identifiable)]
#[horme(primary_key(foo, bar))]
#[horme(table_name = foo)]
struct Foo6 {
    foo: i32,
    #[horme(column_name = baz)]
    bar: i32,
}

fn main() {}
