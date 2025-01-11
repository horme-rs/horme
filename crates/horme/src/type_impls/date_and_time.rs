#![allow(dead_code)]

use crate::deserialize::FromSqlRow;
use crate::expression::AsExpression;
use std::time::SystemTime;

#[derive(AsExpression, FromSqlRow)]
#[horme(foreign_derive)]
#[horme(sql_type = crate::sql_types::Timestamp)]
struct SystemTimeProxy(SystemTime);

#[cfg(feature = "chrono")]
mod chrono {
    extern crate chrono;
    use self::chrono::*;
    use crate::deserialize::FromSqlRow;
    use crate::expression::AsExpression;
    use crate::sql_types::{Date, Interval, Time, Timestamp};

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Date)]
    struct NaiveDateProxy(NaiveDate);

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Time)]
    struct NaiveTimeProxy(NaiveTime);

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Timestamp)]
    #[cfg_attr(
        feature = "backend-postgres",
        horme(sql_type = crate::sql_types::Timestamptz)
    )]
    #[cfg_attr(feature = "backend-mysql", horme(sql_type = crate::sql_types::Datetime))]
    struct NaiveDateTimeProxy(NaiveDateTime);

    #[derive(FromSqlRow)]
    #[horme(foreign_derive)]
    #[cfg_attr(
        any(feature = "backend-postgres", feature = "sqlite"),
        derive(AsExpression)
    )]
    #[cfg_attr(
        feature = "backend-postgres",
        horme(sql_type = crate::sql_types::Timestamptz)
    )]
    #[cfg_attr(feature = "sqlite", horme(sql_type = crate::sql_types::TimestamptzSqlite))]
    struct DateTimeProxy<Tz: TimeZone>(DateTime<Tz>);

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Interval)]
    struct DurationProxy(Duration);
}

#[cfg(feature = "time")]
mod time {
    use time::{Date as NaiveDate, OffsetDateTime, PrimitiveDateTime, Time as NaiveTime};

    use crate::deserialize::FromSqlRow;
    use crate::expression::AsExpression;
    use crate::sql_types::{Date, Time, Timestamp};

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Date)]
    struct NaiveDateProxy(NaiveDate);

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Time)]
    struct NaiveTimeProxy(NaiveTime);

    #[derive(AsExpression, FromSqlRow)]
    #[horme(foreign_derive)]
    #[horme(sql_type = Timestamp)]
    #[cfg_attr(
        feature = "backend-postgres",
        horme(sql_type = crate::sql_types::Timestamptz)
    )]
    #[cfg_attr(feature = "backend-mysql", horme(sql_type = crate::sql_types::Datetime))]
    struct NaiveDateTimeProxy(PrimitiveDateTime);

    #[derive(FromSqlRow)]
    #[horme(foreign_derive)]
    #[cfg_attr(
        any(
            feature = "backend-postgres",
            feature = "sqlite",
            feature = "backend-mysql"
        ),
        derive(AsExpression)
    )]
    #[cfg_attr(
        feature = "backend-postgres",
        horme(sql_type = crate::sql_types::Timestamptz)
    )]
    #[cfg_attr(feature = "sqlite", horme(sql_type = crate::sql_types::TimestamptzSqlite))]
    #[cfg_attr(feature = "backend-mysql", horme(sql_type = crate::sql_types::Datetime))]
    struct DateTimeProxy(OffsetDateTime);
}
