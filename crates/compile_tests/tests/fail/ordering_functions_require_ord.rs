extern crate horme;

use horme::dsl::{max, min};
use horme::*;

table! {
    stuff (b) {
        b -> Bool,
    }
}

fn main() {
    let source = stuff::table.select(max(stuff::b));
    let source = stuff::table.select(min(stuff::b));
}
