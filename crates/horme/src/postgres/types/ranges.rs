use byteorder::{NetworkEndian, ReadBytesExt, WriteBytesExt};
use std::collections::Bound;
use std::io::Write;

use crate::deserialize::{self, FromSql, Queryable};
use crate::expression::bound::Bound as SqlBound;
use crate::expression::AsExpression;
use crate::postgres::{Postgres, PostgresTypeMetadata, PostgresValue};
use crate::query_builder::bind_collector::ByteWrapper;
use crate::serialize::{self, IsNull, Output, ToSql};
use crate::sql_types::*;

// https://github.com/postgres/postgres/blob/113b0045e20d40f726a0a30e33214455e4f1385e/src/include/utils/rangetypes.h#L35-L43
bitflags::bitflags! {
    struct RangeFlags: u8 {
        const EMPTY = 0x01;
        const LB_INC = 0x02;
        const UB_INC = 0x04;
        const LB_INF = 0x08;
        const UB_INF = 0x10;
        const LB_NULL = 0x20;
        const UB_NULL = 0x40;
        const CONTAIN_EMPTY = 0x80;
    }
}

#[cfg(feature = "postgres")]
impl<ST: 'static, T> AsExpression<Range<ST>> for (Bound<T>, Bound<T>) {
    type Expression = SqlBound<Range<ST>, Self>;

    fn as_expression(self) -> Self::Expression {
        SqlBound::new(self)
    }
}

#[cfg(feature = "postgres")]
impl<'a, ST: 'static, T> AsExpression<Range<ST>> for &'a (Bound<T>, Bound<T>) {
    type Expression = SqlBound<Range<ST>, Self>;

    fn as_expression(self) -> Self::Expression {
        SqlBound::new(self)
    }
}

#[cfg(feature = "postgres")]
impl<ST: 'static, T> AsExpression<Nullable<Range<ST>>> for (Bound<T>, Bound<T>) {
    type Expression = SqlBound<Nullable<Range<ST>>, Self>;

    fn as_expression(self) -> Self::Expression {
        SqlBound::new(self)
    }
}

#[cfg(feature = "postgres")]
impl<'a, ST: 'static, T> AsExpression<Nullable<Range<ST>>> for &'a (Bound<T>, Bound<T>) {
    type Expression = SqlBound<Nullable<Range<ST>>, Self>;

    fn as_expression(self) -> Self::Expression {
        SqlBound::new(self)
    }
}

#[cfg(feature = "postgres")]
impl<T, ST> FromSql<Range<ST>, Postgres> for (Bound<T>, Bound<T>)
where
    T: FromSql<ST, Postgres>,
{
    fn from_sql(value: PostgresValue<'_>) -> deserialize::Result<Self> {
        let mut bytes = value.as_bytes();
        let flags: RangeFlags = RangeFlags::from_bits_truncate(bytes.read_u8()?);
        let mut lower_bound = Bound::Unbounded;
        let mut upper_bound = Bound::Unbounded;

        if !flags.contains(RangeFlags::LB_INF) {
            let elem_size = bytes.read_i32::<NetworkEndian>()?;
            let (elem_bytes, new_bytes) = bytes.split_at(elem_size as usize);
            bytes = new_bytes;
            let value = T::from_sql(PostgresValue::new_internal(elem_bytes, &value))?;

            lower_bound = if flags.contains(RangeFlags::LB_INC) {
                Bound::Included(value)
            } else {
                Bound::Excluded(value)
            };
        }

        if !flags.contains(RangeFlags::UB_INF) {
            let _size = bytes.read_i32::<NetworkEndian>()?;
            let value = T::from_sql(PostgresValue::new_internal(bytes, &value))?;

            upper_bound = if flags.contains(RangeFlags::UB_INC) {
                Bound::Included(value)
            } else {
                Bound::Excluded(value)
            };
        }

        Ok((lower_bound, upper_bound))
    }
}

#[cfg(feature = "postgres")]
impl<T, ST> Queryable<Range<ST>, Postgres> for (Bound<T>, Bound<T>)
where
    T: FromSql<ST, Postgres>,
{
    type Row = Self;

    fn build(row: Self) -> deserialize::Result<Self> {
        Ok(row)
    }
}

#[cfg(feature = "postgres")]
impl<ST, T> ToSql<Range<ST>, Postgres> for (Bound<T>, Bound<T>)
where
    T: ToSql<ST, Postgres>,
{
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        let mut flags = match self.0 {
            Bound::Included(_) => RangeFlags::LB_INC,
            Bound::Excluded(_) => RangeFlags::empty(),
            Bound::Unbounded => RangeFlags::LB_INF,
        };

        flags |= match self.1 {
            Bound::Included(_) => RangeFlags::UB_INC,
            Bound::Excluded(_) => RangeFlags::empty(),
            Bound::Unbounded => RangeFlags::UB_INF,
        };

        out.write_u8(flags.bits())?;

        let mut buffer = Vec::new();

        match self.0 {
            Bound::Included(ref value) | Bound::Excluded(ref value) => {
                {
                    let mut inner_buffer =
                        Output::new(ByteWrapper(&mut buffer), out.metadata_lookup());
                    value.to_sql(&mut inner_buffer)?;
                }
                out.write_u32::<NetworkEndian>(buffer.len() as u32)?;
                out.write_all(&buffer)?;
                buffer.clear();
            }
            Bound::Unbounded => {}
        }

        match self.1 {
            Bound::Included(ref value) | Bound::Excluded(ref value) => {
                {
                    let mut inner_buffer =
                        Output::new(ByteWrapper(&mut buffer), out.metadata_lookup());
                    value.to_sql(&mut inner_buffer)?;
                }
                out.write_u32::<NetworkEndian>(buffer.len() as u32)?;
                out.write_all(&buffer)?;
            }
            Bound::Unbounded => {}
        }

        Ok(IsNull::No)
    }
}

#[cfg(feature = "postgres")]
impl<ST, T> ToSql<Nullable<Range<ST>>, Postgres> for (Bound<T>, Bound<T>)
where
    ST: 'static,
    (Bound<T>, Bound<T>): ToSql<Range<ST>, Postgres>,
{
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Postgres>) -> serialize::Result {
        ToSql::<Range<ST>, Postgres>::to_sql(self, out)
    }
}

#[cfg(feature = "postgres")]
impl HasSqlType<Int4range> for Postgres {
    fn metadata(_: &mut Self::MetadataLookup) -> PostgresTypeMetadata {
        PostgresTypeMetadata::new(3904, 3905)
    }
}

#[cfg(feature = "postgres")]
impl HasSqlType<Numrange> for Postgres {
    fn metadata(_: &mut Self::MetadataLookup) -> PostgresTypeMetadata {
        PostgresTypeMetadata::new(3906, 3907)
    }
}

impl HasSqlType<Tsrange> for Postgres {
    fn metadata(_: &mut Self::MetadataLookup) -> PostgresTypeMetadata {
        PostgresTypeMetadata::new(3908, 3909)
    }
}

#[cfg(feature = "postgres")]
impl HasSqlType<Tstzrange> for Postgres {
    fn metadata(_: &mut Self::MetadataLookup) -> PostgresTypeMetadata {
        PostgresTypeMetadata::new(3910, 3911)
    }
}

#[cfg(feature = "postgres")]
impl HasSqlType<Daterange> for Postgres {
    fn metadata(_: &mut Self::MetadataLookup) -> PostgresTypeMetadata {
        PostgresTypeMetadata::new(3912, 3913)
    }
}

#[cfg(feature = "postgres")]
impl HasSqlType<Int8range> for Postgres {
    fn metadata(_: &mut Self::MetadataLookup) -> PostgresTypeMetadata {
        PostgresTypeMetadata::new(3926, 3927)
    }
}
