use std::ops::Add;

use crate::deserialize::{self, FromSql, FromSqlRow};
use crate::expression::AsExpression;
use crate::postgres::{Postgres, PostgresValue};
use crate::serialize::{self, IsNull, Output, ToSql};
use crate::sql_types::{self, Date, Interval, Time, Timestamp, Timestamptz};

#[cfg(feature = "chrono")]
mod chrono;
#[cfg(feature = "quickcheck")]
mod quickcheck_impls;
mod std_time;
#[cfg(feature = "time")]
mod time;

#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, AsExpression, FromSqlRow)]
#[horme(sql_type = Timestamp)]
#[horme(sql_type = Timestamptz)]
/// Timestamps are represented in Postgres as a 64 bit signed integer representing the number of
/// microseconds since January 1st 2000. This struct is a dumb wrapper type, meant only to indicate
/// the integer's meaning.
pub struct PostgresTimestamp(pub i64);

#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, AsExpression, FromSqlRow)]
#[horme(sql_type = Date)]
/// Dates are represented in Postgres as a 32 bit signed integer representing the number of julian
/// days since January 1st 2000. This struct is a dumb wrapper type, meant only to indicate the
/// integer's meaning.
pub struct PostgresDate(pub i32);

/// Time is represented in Postgres as a 64 bit signed integer representing the number of
/// microseconds since midnight. This struct is a dumb wrapper type, meant only to indicate the
/// integer's meaning.
#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, AsExpression, FromSqlRow)]
#[horme(sql_type = Time)]
pub struct PostgresTime(pub i64);

/// Intervals in Postgres are separated into 3 parts. A 64 bit integer representing time in
/// microseconds, a 32 bit integer representing number of days, and a 32 bit integer
/// representing number of months. This struct is a dumb wrapper type, meant only to indicate the
/// meaning of these parts.
#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, AsExpression, FromSqlRow)]
#[horme(sql_type = Interval)]
pub struct PostgresInterval {
    /// The number of whole microseconds
    pub microseconds: i64,
    /// The number of whole days
    pub days: i32,
    /// The number of whole months
    pub months: i32,
}

impl PostgresInterval {
    /// Constructs a new `PostgresInterval`
    ///
    /// No conversion occurs on the arguments. It is valid to provide a number
    /// of microseconds greater than the longest possible day, or a number of
    /// days greater than the longest possible month, as it is impossible to say
    /// how many months are in "40 days" without knowing a precise date.
    pub fn new(microseconds: i64, days: i32, months: i32) -> Self {
        PostgresInterval {
            microseconds,
            days,
            months,
        }
    }

    /// Equivalent to `new(microseconds, 0, 0)`
    pub fn from_microseconds(microseconds: i64) -> Self {
        Self::new(microseconds, 0, 0)
    }

    /// Equivalent to `new(0, days, 0)`
    pub fn from_days(days: i32) -> Self {
        Self::new(0, days, 0)
    }

    /// Equivalent to `new(0, 0, months)`
    pub fn from_months(months: i32) -> Self {
        Self::new(0, 0, months)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::Timestamp, Postgres> for PostgresTimestamp {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<sql_types::BigInt, Postgres>::to_sql(&self.0, out)
    }
}

#[cfg(feature = "postgres")]
impl FromSql<sql_types::Timestamp, Postgres> for PostgresTimestamp {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        FromSql::<sql_types::BigInt, Postgres>::from_sql(bytes).map(PostgresTimestamp)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::Timestamptz, Postgres> for PostgresTimestamp {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<sql_types::Timestamp, Postgres>::to_sql(self, out)
    }
}

#[cfg(feature = "postgres")]
impl FromSql<sql_types::Timestamptz, Postgres> for PostgresTimestamp {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        FromSql::<sql_types::Timestamp, Postgres>::from_sql(bytes)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::Date, Postgres> for PostgresDate {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<sql_types::Integer, Postgres>::to_sql(&self.0, out)
    }
}

#[cfg(feature = "postgres")]
impl FromSql<sql_types::Date, Postgres> for PostgresDate {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        FromSql::<sql_types::Integer, Postgres>::from_sql(bytes).map(PostgresDate)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::Time, Postgres> for PostgresTime {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<sql_types::BigInt, Postgres>::to_sql(&self.0, out)
    }
}

#[cfg(feature = "postgres")]
impl FromSql<sql_types::Time, Postgres> for PostgresTime {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        FromSql::<sql_types::BigInt, Postgres>::from_sql(bytes).map(PostgresTime)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<sql_types::Interval, Postgres> for PostgresInterval {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<sql_types::BigInt, Postgres>::to_sql(&self.microseconds, out)?;
        ToSql::<sql_types::Integer, Postgres>::to_sql(&self.days, out)?;
        ToSql::<sql_types::Integer, Postgres>::to_sql(&self.months, out)?;
        Ok(IsNull::No)
    }
}

#[cfg(feature = "postgres")]
impl FromSql<sql_types::Interval, Postgres> for PostgresInterval {
    fn from_sql(value: PostgresValue<'_>) -> deserialize::Result<Self> {
        Ok(PostgresInterval {
            microseconds: FromSql::<sql_types::BigInt, Postgres>::from_sql(value.subslice(0..8))?,
            days: FromSql::<sql_types::Integer, Postgres>::from_sql(value.subslice(8..12))?,
            months: FromSql::<sql_types::Integer, Postgres>::from_sql(value.subslice(12..16))?,
        })
    }
}

impl Add<PostgresInterval> for PostgresInterval {
    type Output = PostgresInterval;

    fn add(self, other: PostgresInterval) -> Self::Output {
        PostgresInterval {
            microseconds: self.microseconds + other.microseconds,
            days: self.days + other.days,
            months: self.months + other.months,
        }
    }
}
