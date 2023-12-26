extern crate horme;

use horme::sql_types::SqlType;

#[derive(SqlType)]
#[horme(sqlite_type)]
struct Type1;

#[derive(SqlType)]
#[horme(sqlite_type())]
struct Type2;

#[derive(SqlType)]
#[horme(sqlite_type = "foo")]
struct Type3;

#[derive(SqlType)]
#[horme(sqlite_type(name))]
struct Type4;

#[derive(SqlType)]
#[horme(sqlite_type(name()))]
struct Type5;

#[derive(SqlType)]
#[horme(sqlite_type(name = Foo))]
struct Type6;

#[derive(SqlType)]
#[horme(sqlite_type(what))]
struct Type7;

fn main() {}
