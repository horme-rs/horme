extern crate horme;

use horme::expression::ValidGrouping;

#[derive(ValidGrouping)]
#[horme(aggregate = true)]
struct User;

fn main() {}
