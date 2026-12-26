use std::future::Future;

use diesel::Table;
use diesel_async::{AsyncConnection, AsyncConnectionCore};

use crate::{GetConnection, Result};

/// A borrowed batch. No connection is acquired until `execute` is polled.
#[must_use = "call .execute().await to perform the insert"]
pub struct InsertMany<'a, P, T, R> {
    pub(crate) source: &'a mut P,
    pub(crate) table: T,
    pub(crate) rows: &'a [R],
    pub(crate) size: usize,
}

impl<'a, P, T, R> InsertMany<'a, P, T, R> {
    /// Set the maximum rows per statement. Zero is rejected before checkout.
    pub fn chunk_size(mut self, rows: usize) -> Self {
        self.size = rows;
        self
    }

    /// Insert all chunks in one transaction and return the affected row count.
    /// Nested calls use a savepoint. An empty slice needs no connection.
    pub async fn execute(self) -> Result<usize>
    where
        P: GetConnection,
        P::Connection: AsyncConnection,
        T: Table + Copy + Send,
        R: Sync,
        <P::Connection as AsyncConnectionCore>::Backend: InsertChunk<'a, P::Connection, T, R>,
    {
        let Self {
            source,
            table,
            rows,
            size,
        } = self;
        if size == 0 {
            return Err(diesel::result::Error::QueryBuilderError(
                "insert_many chunk size must be positive".into(),
            )
            .into());
        }
        if rows.is_empty() {
            return Ok(0);
        }
        crate::transaction(source, async move |conn| {
            let mut total = 0;
            for chunk in rows.chunks(size) {
                total += <P::Connection as AsyncConnectionCore>::Backend::insert_chunk(
                    conn, table, chunk,
                )
                .await?;
            }
            Ok(total)
        })
        .await
    }
}

#[doc(hidden)]
pub trait InsertChunk<'a, C, T, R: 'a> {
    fn insert_chunk(
        conn: &mut C,
        table: T,
        rows: &'a [R],
    ) -> impl Future<Output = Result<usize>> + Send;
}

#[cfg(any(feature = "postgres", feature = "mysql"))]
macro_rules! native_batch {
    ($backend:ty) => {
        impl<'a, C, T, R, V> InsertChunk<'a, C, T, R> for $backend
        where
            C: AsyncConnection<Backend = $backend>,
            T: Table + Send,
            R: Sync + 'a,
            &'a [R]: diesel::Insertable<T, Values = V>,
            diesel::query_builder::InsertStatement<T, V>:
                diesel_async::methods::ExecuteDsl<C> + Send,
        {
            async fn insert_chunk(conn: &mut C, table: T, rows: &'a [R]) -> Result<usize> {
                Ok(diesel_async::methods::ExecuteDsl::execute(
                    diesel::insert_into(table).values(rows),
                    conn,
                )
                .await?)
            }
        }
    };
}

#[cfg(feature = "postgres")]
native_batch!(diesel::pg::Pg);
#[cfg(feature = "mysql")]
native_batch!(diesel::mysql::Mysql);

#[cfg(feature = "sqlite")]
mod sqlite {
    use diesel::query_builder::{AstPass, QueryBuilder, QueryFragment, QueryId, ValuesClause};
    use diesel::sqlite::{Sqlite, SqliteQueryBuilder};
    use diesel::{Insertable, QueryResult, Table};
    use diesel_async::AsyncConnection;
    use diesel_async::methods::ExecuteDsl;

    use super::InsertChunk;
    use crate::Result;

    // Diesel's SQLite slice insert specializes synchronous ExecuteDsl only.
    // Delegate the target, column names, expressions and binds to Diesel.
    struct Rows<F, T, V> {
        target: F,
        first: ValuesClause<V, T>,
        rest: Vec<V>,
    }

    impl<F, T, V> QueryId for Rows<F, T, V> {
        type QueryId = ();
        const HAS_STATIC_QUERY_ID: bool = false;
    }

    impl<F, T, V> QueryFragment<Sqlite> for Rows<F, T, V>
    where
        F: QueryFragment<Sqlite>,
        ValuesClause<V, T>: QueryFragment<Sqlite>,
        V: QueryFragment<Sqlite>,
    {
        fn walk_ast<'b>(&'b self, mut out: AstPass<'_, 'b, Sqlite>) -> QueryResult<()> {
            out.unsafe_to_cache_prepared();
            out.push_sql("INSERT INTO ");
            self.target.walk_ast(out.reborrow())?;
            out.push_sql(" ");
            self.first.walk_ast(out.reborrow())?;
            for row in &self.rest {
                out.push_sql(", (");
                row.walk_ast(out.reborrow())?;
                out.push_sql(")");
            }
            Ok(())
        }
    }

    // Derived Insertable records can have dynamic query IDs even for required
    // fields. Compare the generated VALUES clauses without serializing binds.
    // DEFAULT VALUES has no tuple and must always be emitted on its own.
    fn shape<V, T>(row: &ValuesClause<V, T>) -> QueryResult<Option<String>>
    where
        ValuesClause<V, T>: QueryFragment<Sqlite>,
        V: QueryFragment<Sqlite> + QueryId,
    {
        if row.values.is_noop(&Sqlite)? {
            return Ok(None);
        }
        if V::HAS_STATIC_QUERY_ID {
            return Ok(Some(String::new()));
        }
        let mut sql = SqliteQueryBuilder::new();
        row.to_sql(&mut sql, &Sqlite)?;
        Ok(Some(sql.finish()))
    }

    impl<'a, C, T, R, V> InsertChunk<'a, C, T, R> for Sqlite
    where
        C: AsyncConnection<Backend = Sqlite>,
        T: Table + Copy + Send,
        T::FromClause: QueryFragment<Sqlite> + Send,
        R: Sync + 'a,
        &'a R: Insertable<T, Values = ValuesClause<V, T>>,
        V: QueryFragment<Sqlite> + QueryId + Send,
        ValuesClause<V, T>: QueryFragment<Sqlite>,
    {
        async fn insert_chunk(conn: &mut C, table: T, rows: &'a [R]) -> Result<usize> {
            let mut values = rows.iter().map(|row| row.values());
            let Some(first) = values.next() else {
                return Ok(0);
            };
            let mut current = shape(&first)?;
            let mut batch = Rows {
                target: table.from_clause(),
                first,
                rest: Vec::with_capacity(rows.len() - 1),
            };
            let mut affected = 0;
            for row in values {
                let next = shape(&row)?;
                if next.is_some() && next == current {
                    batch.rest.push(row.values);
                } else {
                    affected += ExecuteDsl::execute(batch, &mut *conn).await?;
                    current = next;
                    batch = Rows {
                        target: table.from_clause(),
                        first: row,
                        rest: Vec::new(),
                    };
                }
            }
            Ok(affected + ExecuteDsl::execute(batch, conn).await?)
        }
    }
}
