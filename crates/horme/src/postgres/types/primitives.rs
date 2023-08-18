use std::io::prelude::*;

use crate::deserialize::{self, FromSql, Queryable};
use crate::postgres::{Postgres, PostgresValue};
use crate::serialize::{self, IsNull, Output, ToSql};
use crate::sql_types;

#[cfg(feature = "postgres")]
impl FromSql<sql_types::Bool, Postgres> for bool {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        Ok(bytes.as_bytes()[0] != 0)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::Bool, Postgres> for bool {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        out.write_all(&[*self as u8])
            .map(|_| IsNull::No)
            .map_err(Into::into)
    }
}

#[cfg(feature = "postgres")]
impl FromSql<sql_types::CChar, Postgres> for u8 {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        Ok(bytes.as_bytes()[0])
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::CChar, Postgres> for u8 {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        out.write_all(&[*self])
            .map(|_| IsNull::No)
            .map_err(Into::into)
    }
}

#[test]
fn cchar_to_sql() {
    use crate::query_builder::bind_collector::ByteWrapper;

    let mut buffer = Vec::new();
    let mut bytes = Output::test(ByteWrapper(&mut buffer));
    ToSql::<sql_types::CChar, Postgres>::to_sql(&b'A', &mut bytes).unwrap();
    ToSql::<sql_types::CChar, Postgres>::to_sql(&b'\xc4', &mut bytes).unwrap();
    assert_eq!(buffer, vec![65u8, 196u8]);
}

#[test]
fn cchar_from_sql() {
    let result = <u8 as FromSql<sql_types::CChar, Postgres>>::from_nullable_sql(None);
    assert_eq!(
        result.unwrap_err().to_string(),
        "Unexpected null for non-null column"
    );
}

/// The returned pointer is *only* valid for the lifetime to the argument of
/// `from_sql`. This impl is intended for uses where you want to write a new
/// impl in terms of `String`, but don't want to allocate. We have to return a
/// raw pointer instead of a reference with a lifetime due to the structure of
/// `FromSql`
#[cfg(feature = "postgres")]
impl FromSql<sql_types::Text, Postgres> for *const str {
    fn from_sql(value: PostgresValue<'_>) -> deserialize::Result<Self> {
        use std::str;
        let string = str::from_utf8(value.as_bytes())?;
        Ok(string as *const _)
    }
}

#[cfg(feature = "postgres")]
impl Queryable<sql_types::VarChar, Postgres> for *const str {
    type Row = Self;

    fn build(row: Self::Row) -> deserialize::Result<Self> {
        Ok(row)
    }
}

/// The returned pointer is *only* valid for the lifetime to the argument of
/// `from_sql`. This impl is intended for uses where you want to write a new
/// impl in terms of `Vec<u8>`, but don't want to allocate. We have to return a
/// raw pointer instead of a reference with a lifetime due to the structure of
/// `FromSql`
#[cfg(feature = "postgres")]
impl FromSql<sql_types::Binary, Postgres> for *const [u8] {
    fn from_sql(value: PostgresValue<'_>) -> deserialize::Result<Self> {
        Ok(value.as_bytes() as *const _)
    }
}

#[cfg(feature = "postgres")]
impl Queryable<sql_types::Binary, Postgres> for *const [u8] {
    type Row = Self;

    fn build(row: Self::Row) -> deserialize::Result<Self> {
        Ok(row)
    }
}

#[test]
fn bool_to_sql() {
    use crate::query_builder::bind_collector::ByteWrapper;

    let mut buffer = Vec::new();
    let mut bytes = Output::test(ByteWrapper(&mut buffer));
    ToSql::<sql_types::Bool, Postgres>::to_sql(&true, &mut bytes).unwrap();
    ToSql::<sql_types::Bool, Postgres>::to_sql(&false, &mut bytes).unwrap();
    assert_eq!(buffer, vec![1u8, 0u8]);
}

#[test]
fn no_bool_from_sql() {
    let result = <bool as FromSql<sql_types::Bool, Postgres>>::from_nullable_sql(None);
    assert_eq!(
        result.unwrap_err().to_string(),
        "Unexpected null for non-null column"
    );
}
