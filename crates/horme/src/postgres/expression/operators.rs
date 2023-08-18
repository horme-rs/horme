use crate::backend::{Backend, HormeReserveSpecialization};
use crate::expression::expression_types::NotSelectable;
use crate::expression::{TypedExpressionType, ValidGrouping};
use crate::postgres::Postgres;
use crate::query_builder::update_statement::changeset::AssignmentTarget;
use crate::query_builder::{AstPass, QueryFragment, QueryId};
use crate::sql_types::{
    Array, Bigint, Binary, Bool, HormeNumericOps, Inet, Integer, Jsonb, SqlType, Text,
};
use crate::{Column, QueryResult};

__horme_infix_operator!(IsDistinctFrom, " IS DISTINCT FROM ", ConstantNullability Bool, backend: Postgres);
__horme_infix_operator!(IsNotDistinctFrom, " IS NOT DISTINCT FROM ", ConstantNullability Bool, backend: Postgres);
infix_operator!(OverlapsWith, " && ", backend: Postgres);
infix_operator!(Contains, " @> ", backend: Postgres);
infix_operator!(IsContainedBy, " <@ ", backend: Postgres);
infix_operator!(ILike, " ILIKE ", backend: Postgres);
infix_operator!(NotILike, " NOT ILIKE ", backend: Postgres);
infix_operator!(SimilarTo, " SIMILAR TO ", backend: Postgres);
infix_operator!(NotSimilarTo, " NOT SIMILAR TO ", backend: Postgres);
postfix_operator!(NullsFirst, " NULLS FIRST", NotSelectable, backend: Postgres);
postfix_operator!(NullsLast, " NULLS LAST", NotSelectable, backend: Postgres);
infix_operator!(ContainsNet, " >> ", backend: Postgres);
infix_operator!(ContainsNetLoose, " >>= ", backend: Postgres);
infix_operator!(IsContainedByNet, " << ", backend: Postgres);
infix_operator!(IsContainedByNetLoose, " <<= ", backend: Postgres);
infix_operator!(AndNet, " & ", Inet, backend: Postgres);
infix_operator!(OrNet, " | ", Inet, backend: Postgres);
infix_operator!(DifferenceNet, " - ", Bigint, backend: Postgres);
infix_operator!(ConcatJsonb, " || ", Jsonb, backend: Postgres);
infix_operator!(HasKeyJsonb, " ? ", backend: Postgres);
infix_operator!(HasAnyKeyJsonb, " ?| ", backend: Postgres);
infix_operator!(HasAllKeysJsonb, " ?& ", backend: Postgres);
infix_operator!(ContainsJsonb, " @> ", backend: Postgres);
infix_operator!(IsContainedByJsonb, " <@ ", backend: Postgres);
infix_operator!(RemoveFromJsonb, " - ", Jsonb, backend: Postgres);
__horme_infix_operator!(
    RetrieveAsObjectJson,
    " -> ",
    __horme_internal_SameResultAsInput,
    backend: Postgres
);
infix_operator!(RetrieveAsTextJson, " ->> ", Text, backend: Postgres);
__horme_infix_operator!(
    RetrieveByPathAsObjectJson,
    " #> ",
    __horme_internal_SameResultAsInput,
    backend: Postgres
);
infix_operator!(RetrieveByPathAsTextJson, " #>> ", Text, backend: Postgres);
infix_operator!(RemoveByPathFromJsonb, " #-", Jsonb, backend: Postgres);
infix_operator!(ConcatBinary, " || ", Binary, backend: Postgres);
infix_operator!(LikeBinary, " LIKE ", backend: Postgres);
infix_operator!(NotLikeBinary, " NOT LIKE ", backend: Postgres);
__horme_infix_operator!(
    ConcatArray,
    " || ",
    __horme_internal_SameResultAsInput,
    backend: Postgres
);

#[derive(Debug, Clone, Copy, QueryId, HormeNumericOps, ValidGrouping)]
#[doc(hidden)]
pub struct ArrayIndex<L, R> {
    pub(crate) array_expr: L,
    pub(crate) index_expr: R,
}

impl<L, R> ArrayIndex<L, R> {
    pub fn new(array_expr: L, index_expr: R) -> Self {
        Self {
            array_expr,
            index_expr,
        }
    }
}

impl<L, R, ST> crate::expression::Expression for ArrayIndex<L, R>
where
    L: crate::expression::Expression<SqlType = Array<ST>>,
    R: crate::expression::Expression<SqlType = Integer>,
    ST: SqlType + TypedExpressionType,
{
    type SqlType = ST;
}

impl_selectable_expression!(ArrayIndex<L, R>);

impl<L, R> QueryFragment<Postgres> for ArrayIndex<L, R>
where
    L: QueryFragment<Postgres>,
    R: QueryFragment<Postgres>,
{
    fn walk_ast<'b>(
        &'b self,
        mut out: crate::query_builder::AstPass<'_, 'b, Postgres>,
    ) -> crate::result::QueryResult<()> {
        self.array_expr.walk_ast(out.reborrow())?;
        out.push_sql("[");
        self.index_expr.walk_ast(out.reborrow())?;
        out.push_sql("]");
        Ok(())
    }
}

impl<L, R> AssignmentTarget for ArrayIndex<L, R>
where
    L: Column,
{
    type Table = <L as Column>::Table;
    type QueryAstNode = ArrayIndex<UncorrelatedColumn<L>, R>;

    fn into_target(self) -> Self::QueryAstNode {
        ArrayIndex::new(UncorrelatedColumn(self.array_expr), self.index_expr)
    }
}

/// Signifies that this column should be rendered without its 'correlation'
/// (i.e. table name prefix). For update statements, fully qualified column
/// names aren't allowed.
#[derive(Debug)]
pub struct UncorrelatedColumn<C>(C);

impl<C, DB> QueryFragment<DB> for UncorrelatedColumn<C>
where
    C: Column,
    DB: Backend + HormeReserveSpecialization,
{
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, DB>) -> QueryResult<()> {
        out.push_identifier(C::NAME)
    }
}
