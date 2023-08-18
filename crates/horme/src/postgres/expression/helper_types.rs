use crate::dsl::{AsExpr, AsExprOf, SqlTypeOf};
use crate::expression::grouped::Grouped;
use crate::postgres::types::sql_types::Array;
use crate::sql_types::{Binary, Inet, Integer, Jsonb, VarChar};

/// The return type of [`lhs.ilike(rhs)`](super::expression_methods::PostgresTextExpressionMethods::ilike)
#[cfg(feature = "postgres")]
pub type ILike<Lhs, Rhs> = Grouped<super::operators::ILike<Lhs, AsExprOf<Rhs, VarChar>>>;

/// The return type of [`lhs.not_ilike(rhs)`](super::expression_methods::PostgresTextExpressionMethods::not_ilike)
#[cfg(feature = "postgres")]
pub type NotILike<Lhs, Rhs> = Grouped<super::operators::NotILike<Lhs, AsExprOf<Rhs, VarChar>>>;

/// The return type of [`lhs.similar_to(rhs)`](super::expression_methods::PostgresTextExpressionMethods::similar_to)
#[cfg(feature = "postgres")]
pub type SimilarTo<Lhs, Rhs> = Grouped<super::operators::SimilarTo<Lhs, AsExprOf<Rhs, VarChar>>>;

/// The return type of [`lhs.not_similar_to(rhs)`](super::expression_methods::PostgresTextExpressionMethods::not_similar_to)
#[cfg(feature = "postgres")]
pub type NotSimilarTo<Lhs, Rhs> =
    Grouped<super::operators::NotSimilarTo<Lhs, AsExprOf<Rhs, VarChar>>>;

/// The return type of [`lhs.is_not_distinct_from(rhs)`](super::expression_methods::PostgresExpressionMethods::is_not_distinct_from)
#[cfg(feature = "postgres")]
pub type IsNotDistinctFrom<Lhs, Rhs> =
    Grouped<super::operators::IsNotDistinctFrom<Lhs, AsExpr<Rhs, Lhs>>>;

/// The return type of [`lhs.is_distinct_from(rhs)`](super::expression_methods::PostgresExpressionMethods::is_distinct_from)
#[cfg(feature = "postgres")]
pub type IsDistinctFrom<Lhs, Rhs> =
    Grouped<super::operators::IsDistinctFrom<Lhs, AsExpr<Rhs, Lhs>>>;

/// The return type of [`lhs.overlaps_with(rhs)`](super::expression_methods::PostgresArrayExpressionMethods::overlaps_with)
#[cfg(feature = "postgres")]
pub type OverlapsWith<Lhs, Rhs> = Grouped<super::operators::OverlapsWith<Lhs, AsExpr<Rhs, Lhs>>>;

/// The return type of [`lhs.contains(rhs)`](super::expression_methods::PostgresArrayExpressionMethods::contains)
/// for array expressions
#[cfg(feature = "postgres")]
pub type ArrayContains<Lhs, Rhs> = Grouped<super::operators::Contains<Lhs, AsExpr<Rhs, Lhs>>>;

/// The return type of [`lhs.contains(rhs)`](super::expression_methods::PostgresRangeExpressionMethods::contains)
/// for range expressions
#[cfg(feature = "postgres")]
pub type RangeContains<Lhs, Rhs> = Grouped<
    super::operators::Contains<
        Lhs,
        AsExprOf<Rhs, <SqlTypeOf<Lhs> as super::expression_methods::RangeHelper>::Inner>,
    >,
>;

/// The return type of [`lhs.is_contained_by(rhs)`](super::expression_methods::PostgresArrayExpressionMethods::is_contained_by)
#[cfg(feature = "postgres")]
pub type IsContainedBy<Lhs, Rhs> = Grouped<super::operators::IsContainedBy<Lhs, AsExpr<Rhs, Lhs>>>;

/// The return type of [`expr.nulls_first()`](super::expression_methods::PostgresSortExpressionMethods::nulls_first)
#[cfg(feature = "postgres")]
pub type NullsFirst<T> = super::operators::NullsFirst<T>;

/// The return type of [`expr.nulls_last()`](super::expression_methods::PostgresSortExpressionMethods::nulls_last)
#[cfg(feature = "postgres")]
pub type NullsLast<T> = super::operators::NullsLast<T>;

/// The return type of [`expr.at_time_zone(tz)`](super::expression_methods::PostgresTimestampExpressionMethods::at_time_zone)
#[cfg(feature = "postgres")]
pub type AtTimeZone<Lhs, Rhs> =
    Grouped<super::date_and_time::AtTimeZone<Lhs, AsExprOf<Rhs, VarChar>>>;

/// The return type of [`lhs.contains(rhs)`](super::expression_methods::PostgresNetExpressionMethods::contains)
/// for network types
#[cfg(feature = "postgres")]
pub type ContainsNet<Lhs, Rhs> = Grouped<super::operators::ContainsNet<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lhs.contains_or_eq(rhs)`](super::expression_methods::PostgresNetExpressionMethods::contains_or_eq)
#[cfg(feature = "postgres")]
pub type ContainsNetLoose<Lhs, Rhs> =
    Grouped<super::operators::ContainsNetLoose<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lhs.is_contained_by(rhs)`]((super::expression_methods::PostgresNetExpressionMethods::is_contained_by)
/// for network types
#[cfg(feature = "postgres")]
pub type IsContainedByNet<Lhs, Rhs> =
    Grouped<super::operators::IsContainedByNet<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lhs.is_contained_by_or_eq(rhs)`](super::expression_methods::PostgresNetExpressionMethods::is_contained_by_or_eq)
#[cfg(feature = "postgres")]
pub type IsContainedByNetLoose<Lhs, Rhs> =
    Grouped<super::operators::IsContainedByNetLoose<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lhs.overlaps_with(rhs)`](super::expression_methods::PostgresNetExpressionMethods::overlaps_with)
/// for network types
#[cfg(feature = "postgres")]
pub type OverlapsWithNet<Lhs, Rhs> =
    Grouped<super::operators::OverlapsWith<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lsh.and(rhs)`](super::expression_methods::PostgresNetExpressionMethods::and) for network types
#[cfg(feature = "postgres")]
pub type AndNet<Lhs, Rhs> = Grouped<super::operators::AndNet<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lsh.or(rhs)`](super::expression_methods::PostgresNetExpressionMethods::or) for network types
#[cfg(feature = "postgres")]
pub type OrNet<Lhs, Rhs> = Grouped<super::operators::OrNet<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lsh.diff(rhs)`](super::expression_methods::PostgresNetExpressionMethods::diff)
#[cfg(feature = "postgres")]
pub type DifferenceNet<Lhs, Rhs> =
    Grouped<super::operators::DifferenceNet<Lhs, AsExprOf<Rhs, Inet>>>;

/// The return type of [`lsh.concat(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::concat)
#[cfg(feature = "postgres")]
pub type ConcatJsonb<Lhs, Rhs> = Grouped<super::operators::ConcatJsonb<Lhs, AsExprOf<Rhs, Jsonb>>>;

/// The return type of [`lsh.has_key(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::has_key)
#[cfg(feature = "postgres")]
pub type HasKeyJsonb<Lhs, Rhs> =
    Grouped<super::operators::HasKeyJsonb<Lhs, AsExprOf<Rhs, VarChar>>>;

/// The return type of [`lsh.has_any_key(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::has_any_key)
#[cfg(feature = "postgres")]
pub type HasAnyKeyJsonb<Lhs, Rhs> =
    Grouped<super::operators::HasAnyKeyJsonb<Lhs, AsExprOf<Rhs, Array<VarChar>>>>;

/// The return type of [`lsh.has_all_keys(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::has_all_keys)
#[cfg(feature = "postgres")]
pub type HasAllKeysJsonb<Lhs, Rhs> =
    Grouped<super::operators::HasAllKeysJsonb<Lhs, AsExprOf<Rhs, Array<VarChar>>>>;

/// The return type of [`lsh.contains(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::contains)
/// for jsonb types
#[cfg(feature = "postgres")]
pub type ContainsJsonb<Lhs, Rhs> =
    Grouped<super::operators::ContainsJsonb<Lhs, AsExprOf<Rhs, Jsonb>>>;

/// The return type of [`lsh.is_contained_by(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::is_contained_by)
/// for jsonb types
#[cfg(feature = "postgres")]
pub type IsContainedByJsonb<Lhs, Rhs> =
    Grouped<super::operators::IsContainedByJsonb<Lhs, AsExprOf<Rhs, Jsonb>>>;

/// The return type of [`lhs.index(rhs)`](super::expression_methods::PostgresArrayExpressionMethods::index)
#[cfg(feature = "postgres")]
pub type ArrayIndex<Lhs, Rhs> = super::operators::ArrayIndex<Lhs, AsExprOf<Rhs, Integer>>;

/// The return type of [`lhs.remove(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::remove)
#[cfg(feature = "postgres")]
pub type RemoveFromJsonb<Lhs, Rhs, ST> =
    Grouped<super::operators::RemoveFromJsonb<Lhs, AsExprOf<Rhs, ST>>>;

/// The return type of [`lhs.retrieve_as_object(rhs)`](super::expression_methods::PostgresAnyJsonExpressionMethods::retrieve_as_object)
#[cfg(feature = "postgres")]
pub type RetrieveAsObjectJson<Lhs, Rhs, ST> =
    Grouped<super::operators::RetrieveAsObjectJson<Lhs, AsExprOf<Rhs, ST>>>;

/// The return type of [`lhs.retrieve_as_text(rhs)`](super::expression_methods::PostgresAnyJsonExpressionMethods::retrieve_as_text)
#[cfg(feature = "postgres")]
pub type RetrieveAsTextJson<Lhs, Rhs, ST> =
    Grouped<super::operators::RetrieveAsTextJson<Lhs, AsExprOf<Rhs, ST>>>;

/// The return type of [`lhs.retrieve_by_path_as_object(rhs)`](super::expression_methods::PostgresAnyJsonExpressionMethods::retrieve_by_path_as_object)
#[cfg(feature = "postgres")]
pub type RetrieveByPathAsObjectJson<Lhs, Rhs> =
    Grouped<super::operators::RetrieveByPathAsObjectJson<Lhs, AsExprOf<Rhs, Array<VarChar>>>>;

/// The return type of [`lhs.retrieve_by_path_as_text(rhs)`](super::expression_methods::PostgresAnyJsonExpressionMethods::retrieve_by_path_as_text)
#[cfg(feature = "postgres")]
pub type RetrieveByPathAsTextJson<Lhs, Rhs> =
    Grouped<super::operators::RetrieveByPathAsTextJson<Lhs, AsExprOf<Rhs, Array<VarChar>>>>;

/// The return type of [`lhs.remove_by_path(rhs)`](super::expression_methods::PostgresJsonbExpressionMethods::remove_by_path)
#[cfg(feature = "postgres")]
pub type RemoveByPathFromJsonb<Lhs, Rhs> =
    Grouped<super::operators::RemoveByPathFromJsonb<Lhs, AsExprOf<Rhs, Array<VarChar>>>>;

/// The return type of [`lhs.remove_by_path(rhs)`](super::expression_methods::PostgresBinaryExpressionMethods::concat)
#[cfg(feature = "postgres")]
pub type ConcatBinary<Lhs, Rhs> =
    Grouped<super::operators::ConcatBinary<Lhs, AsExprOf<Rhs, Binary>>>;

/// The return type of [`lhs.remove_by_path(rhs)`](super::expression_methods::PostgresBinaryExpressionMethods::like)
#[cfg(feature = "postgres")]
pub type LikeBinary<Lhs, Rhs> = Grouped<super::operators::LikeBinary<Lhs, AsExprOf<Rhs, Binary>>>;

/// The return type of [`lhs.remove_by_path(rhs)`](super::expression_methods::PostgresBinaryExpressionMethods::not_like)
#[cfg(feature = "postgres")]
pub type NotLikeBinary<Lhs, Rhs> =
    Grouped<super::operators::NotLikeBinary<Lhs, AsExprOf<Rhs, Binary>>>;

/// The return type of [`lhs.concat(rhs)`](super::expression_methods::PostgresArrayExpressionMethods::concat)
#[cfg(feature = "postgres")]
pub type ConcatArray<Lhs, Rhs> = Grouped<super::operators::ConcatArray<Lhs, AsExpr<Rhs, Lhs>>>;
