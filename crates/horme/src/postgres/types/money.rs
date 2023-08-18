//! Support for Money values under PostgreSQL.
use std::ops::{Add, AddAssign, Sub, SubAssign};

use crate::deserialize::{self, FromSql, FromSqlRow};
use crate::expression::AsExpression;
use crate::postgres::{Postgres, PostgresValue};
use crate::serialize::{self, Output, ToSql};
use crate::sql_types::{BigInt, Money};

/// Money is represented in Postgres as a 64 bit signed integer.  This struct is a dumb wrapper
/// type, meant only to indicate the integer's meaning.  The fractional precision of the value is
/// determined by the [`lc_monetary` setting of the database](https://www.postgresql.org/docs/9.6/static/datatype-money.html).
/// This struct is re-exported as `Cents` as a convenient and conventional expression of a typical
/// unit of 1/100th of currency. For other names or precisions, users might consider a differently
/// named `use` of the `PostgresMoney` struct.
///
/// ```rust
/// use horme::data_types::PostgresMoney as Pence; // 1/100th unit of Pound
/// use horme::data_types::PostgresMoney as Fils;  // 1/1000th unit of Dinar
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, AsExpression, FromSqlRow)]
#[horme(sql_type = Money)]
pub struct PostgresMoney(pub i64);

#[cfg(feature = "postgres")]
impl FromSql<Money, Postgres> for PostgresMoney {
    fn from_sql(bytes: PostgresValue<'_>) -> deserialize::Result<Self> {
        FromSql::<BigInt, Postgres>::from_sql(bytes).map(PostgresMoney)
    }
}

#[cfg(feature = "postgres")]
impl ToSql<Money, Postgres> for PostgresMoney {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<BigInt, Postgres>::to_sql(&self.0, out)
    }
}

impl Add for PostgresMoney {
    type Output = Self;
    /// # Panics
    ///
    /// Performs a checked addition, and will `panic!` on overflow in both `debug` and `release`.
    fn add(self, rhs: PostgresMoney) -> Self::Output {
        self.0
            .checked_add(rhs.0)
            .map(PostgresMoney)
            .expect("overflow adding money amounts")
    }
}

impl AddAssign for PostgresMoney {
    /// # Panics
    ///
    /// Performs a checked addition, and will `panic!` on overflow in both `debug` and `release`.
    fn add_assign(&mut self, rhs: PostgresMoney) {
        self.0 = self
            .0
            .checked_add(rhs.0)
            .expect("overflow adding money amounts")
    }
}

impl Sub for PostgresMoney {
    type Output = Self;
    /// # Panics
    ///
    /// Performs a checked subtraction, and will `panic!` on underflow in both `debug` and `release`.
    fn sub(self, rhs: PostgresMoney) -> Self::Output {
        self.0
            .checked_sub(rhs.0)
            .map(PostgresMoney)
            .expect("underflow subtracting money amounts")
    }
}

impl SubAssign for PostgresMoney {
    /// # Panics
    ///
    /// Performs a checked subtraction, and will `panic!` on underflow in both `debug` and `release`.
    fn sub_assign(&mut self, rhs: PostgresMoney) {
        self.0 = self
            .0
            .checked_sub(rhs.0)
            .expect("underflow subtracting money amounts")
    }
}

#[cfg(feature = "quickcheck")]
mod quickcheck_impls {
    extern crate quickcheck;

    use self::quickcheck::{Arbitrary, Gen};
    use super::PostgresMoney;

    impl Arbitrary for PostgresMoney {
        fn arbitrary(g: &mut Gen) -> Self {
            PostgresMoney(i64::arbitrary(g))
        }
    }
}

#[test]
fn add_money() {
    let c1 = PostgresMoney(123);
    let c2 = PostgresMoney(456);
    assert_eq!(PostgresMoney(579), c1 + c2);
}

#[test]
fn add_assign_money() {
    let mut c1 = PostgresMoney(123);
    c1 += PostgresMoney(456);
    assert_eq!(PostgresMoney(579), c1);
}

#[test]
#[should_panic(expected = "overflow adding money amounts")]
fn add_money_overflow() {
    let c1 = PostgresMoney(::std::i64::MAX);
    let c2 = PostgresMoney(1);
    let _overflow = c1 + c2;
}

#[test]
#[should_panic(expected = "overflow adding money amounts")]
fn add_assign_money_overflow() {
    let mut c1 = PostgresMoney(::std::i64::MAX);
    c1 += PostgresMoney(1);
}

#[test]
fn sub_money() {
    let c1 = PostgresMoney(123);
    let c2 = PostgresMoney(456);
    assert_eq!(PostgresMoney(-333), c1 - c2);
}

#[test]
fn sub_assign_money() {
    let mut c1 = PostgresMoney(123);
    c1 -= PostgresMoney(456);
    assert_eq!(PostgresMoney(-333), c1);
}

#[test]
#[should_panic(expected = "underflow subtracting money amounts")]
fn sub_money_underflow() {
    let c1 = PostgresMoney(::std::i64::MIN);
    let c2 = PostgresMoney(1);
    let _underflow = c1 - c2;
}

#[test]
#[should_panic(expected = "underflow subtracting money amounts")]
fn sub_assign_money_underflow() {
    let mut c1 = PostgresMoney(::std::i64::MIN);
    c1 -= PostgresMoney(1);
}
