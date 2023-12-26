extern crate horme;

use horme::deserialize::FromSqlRow;
use horme::expression::{AsExpression, ValidGrouping};

#[derive(ValidGrouping)]
#[horme(foreign_derive = true)]
struct User1;

#[derive(ValidGrouping)]
#[horme(foreign_derive)]
struct User2;

#[derive(AsExpression)]
#[horme(sql_type = bool)]
#[horme(foreign_derive)]
struct User3;

#[derive(FromSqlRow)]
#[horme(foreign_derive)]
struct User4;

fn main() {}
