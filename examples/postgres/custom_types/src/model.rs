use horme::deserialize::{self, FromSql, FromSqlRow};
use horme::expression::AsExpression;
use horme::postgres::{Postgres, PostgresValue};
use horme::serialize::{self, IsNull, Output, ToSql};
use std::io::Write;

#[derive(Debug, AsExpression, FromSqlRow)]
#[horme(sql_type = crate::schema::sql_types::Language)]
pub enum Language {
    En,
    Ru,
    De,
}

impl ToSql<crate::schema::sql_types::Language, Postgres> for Language {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        match *self {
            Language::En => out.write_all(b"en")?,
            Language::Ru => out.write_all(b"ru")?,
            Language::De => out.write_all(b"de")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<crate::schema::sql_types::Language, Postgres> for Language {
    fn from_sql(bytes: PostgresValue) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"en" => Ok(Language::En),
            b"ru" => Ok(Language::Ru),
            b"de" => Ok(Language::De),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}
