use crate::expression::array_comparison::{In, Many, MaybeEmpty, NotIn};
use crate::postgres::backend::PostgresStyleArrayComparison;
use crate::postgres::types::sql_types::Array;
use crate::postgres::Postgres;
use crate::query_builder::locking_clause::{
    ForKeyShare, ForNoKeyUpdate, ForShare, ForUpdate, NoModifier, NoWait, SkipLocked,
};
use crate::query_builder::upsert::into_conflict_clause::OnConflictSelectWrapper;
use crate::query_builder::upsert::on_conflict_target_decorations::DecoratedConflictTarget;
use crate::query_builder::{AstPass, QueryFragment};
use crate::result::QueryResult;
use crate::serialize::ToSql;
use crate::sql_types::{HasSqlType, SingleValue};

impl QueryFragment<Postgres> for ForUpdate {
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_sql(" FOR UPDATE");
        Ok(())
    }
}

impl QueryFragment<Postgres> for ForNoKeyUpdate {
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_sql(" FOR NO KEY UPDATE");
        Ok(())
    }
}

impl QueryFragment<Postgres> for ForShare {
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_sql(" FOR SHARE");
        Ok(())
    }
}

impl QueryFragment<Postgres> for ForKeyShare {
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_sql(" FOR KEY SHARE");
        Ok(())
    }
}

impl QueryFragment<Postgres> for NoModifier {
    fn walk_ast<'b>(&'b self, _out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        Ok(())
    }
}

impl QueryFragment<Postgres> for SkipLocked {
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_sql(" SKIP LOCKED");
        Ok(())
    }
}

impl QueryFragment<Postgres> for NoWait {
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_sql(" NOWAIT");
        Ok(())
    }
}

impl<T, U> QueryFragment<Postgres, PostgresStyleArrayComparison> for In<T, U>
where
    T: QueryFragment<Postgres>,
    U: QueryFragment<Postgres> + MaybeEmpty,
{
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        self.left.walk_ast(out.reborrow())?;
        out.push_sql(" = ANY(");
        self.values.walk_ast(out.reborrow())?;
        out.push_sql(")");
        Ok(())
    }
}

impl<T, U> QueryFragment<Postgres, PostgresStyleArrayComparison> for NotIn<T, U>
where
    T: QueryFragment<Postgres>,
    U: QueryFragment<Postgres> + MaybeEmpty,
{
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        self.left.walk_ast(out.reborrow())?;
        out.push_sql(" != ALL(");
        self.values.walk_ast(out.reborrow())?;
        out.push_sql(")");
        Ok(())
    }
}

impl<ST, I> QueryFragment<Postgres, PostgresStyleArrayComparison> for Many<ST, I>
where
    ST: SingleValue,
    Vec<I>: ToSql<Array<ST>, Postgres>,
    Postgres: HasSqlType<ST>,
{
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        out.push_bind_param::<Array<ST>, Vec<I>>(&self.values)
    }
}

impl<T, U> QueryFragment<Postgres, crate::postgres::backend::PostgresOnConflictClause>
    for DecoratedConflictTarget<T, U>
where
    T: QueryFragment<Postgres>,
    U: QueryFragment<Postgres>,
{
    fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Postgres>) -> QueryResult<()> {
        self.target.walk_ast(out.reborrow())?;
        self.where_clause.walk_ast(out.reborrow())?;
        Ok(())
    }
}

impl<S> QueryFragment<crate::postgres::Postgres> for OnConflictSelectWrapper<S>
where
    S: QueryFragment<crate::postgres::Postgres>,
{
    fn walk_ast<'b>(&'b self, out: AstPass<'_, 'b, crate::postgres::Postgres>) -> QueryResult<()> {
        self.0.walk_ast(out)
    }
}
