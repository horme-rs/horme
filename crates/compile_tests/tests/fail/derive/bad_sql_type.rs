extern crate horme;
use horme::expression::AsExpression;

#[derive(AsExpression)]
#[horme(sql_type)]
struct Lol;

#[derive(AsExpression)]
#[horme(sql_type(Foo))]
struct Lol2;

#[derive(AsExpression)]
#[horme(sql_type = "foo")]
struct Lol3;

#[derive(AsExpression)]
#[horme(sql_type = 1omg)]
struct Lol4;

fn main() {}
