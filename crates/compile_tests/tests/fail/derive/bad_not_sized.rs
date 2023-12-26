extern crate horme;
use horme::expression::AsExpression;

#[derive(AsExpression)]
#[horme(not_sized = true)]
struct Lol;

fn main() {}
