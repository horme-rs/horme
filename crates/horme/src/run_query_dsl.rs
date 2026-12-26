use std::future::Future;

use diesel::query_dsl::methods::LimitDsl;
use diesel_async::methods::{ExecuteDsl, LoadQuery};

use crate::{GetConnection, Result};

pub(crate) struct QueryLease<'a, P: GetConnection + 'a>(pub(crate) Option<P::Lease<'a>>);

impl<P: GetConnection> Drop for QueryLease<'_, P> {
    fn drop(&mut self) {
        if let Some(lease) = self.0.take() {
            P::discard_query_lease(lease);
        }
    }
}

// Keep the concrete upstream future and its borrowing lifetimes. Disarm
// the lease on all completed queries, including ordinary database errors.
macro_rules! query {
    ($source:ident, $conn:ident, $operation:expr) => {{
        let lease = $source.get_mut_conn().await?;
        crate::scope::begin(&*lease)?;
        let mut guard = QueryLease::<P>(Some(lease));
        let $conn = guard.0.as_deref_mut().expect("acquired a lease");
        let result = $operation.await;
        if !matches!(
            result,
            Err(diesel::result::Error::DatabaseError(..)
                | diesel::result::Error::BrokenTransactionManager)
        ) {
            crate::scope::finish(&*$conn);
        }
        drop(guard.0.take());
        result.map_err(crate::Error::from)
    }};
}

/// Execute a custom command that implements Diesel-async's `ExecuteDsl`
/// without requiring it to represent a selectable Diesel query.
pub async fn execute<P: GetConnection, Q: ExecuteDsl<P::Connection> + Send>(
    command: Q,
    source: &mut P,
) -> Result<usize> {
    query!(source, conn, ExecuteDsl::execute(command, &mut *conn))
}

/// Execute Diesel queries with a lease acquired inside each operation's future.
///
/// Buffered results are materialized before releasing the lease. For streaming,
/// acquire a lease explicitly and call `diesel_async::RunQueryDsl::load_stream`.
pub trait RunQueryDsl<P: GetConnection>: Sized {
    /// Execute a command and release its lease before returning the row count.
    fn execute(self, source: &mut P) -> impl Future<Output = Result<usize>> + Send
    where
        Self: ExecuteDsl<P::Connection> + Send,
    {
        execute(self, source)
    }

    /// Load all rows and release the lease before returning the owned vector.
    fn load<'query, U: Send>(self, source: &mut P) -> impl Future<Output = Result<Vec<U>>> + Send
    where
        Self: LoadQuery<'query, P::Connection, U> + Send + 'query,
    {
        async move {
            query!(
                source,
                conn,
                diesel_async::RunQueryDsl::load(self, &mut *conn)
            )
        }
    }

    /// Return the first affected row, or `Error::Query(NotFound)`.
    /// This preserves the SQL, including multi-row RETURNING. Use `first`
    /// to bound a SELECT that could match many rows.
    fn get_result<'query, U: Send>(self, source: &mut P) -> impl Future<Output = Result<U>> + Send
    where
        Self: LoadQuery<'query, P::Connection, U> + Send + 'query,
    {
        async move {
            query!(
                source,
                conn,
                diesel_async::RunQueryDsl::get_result(self, &mut *conn)
            )
        }
    }

    /// Alias for `get_result`.
    fn get<'query, U: Send>(self, source: &mut P) -> impl Future<Output = Result<U>> + Send
    where
        Self: LoadQuery<'query, P::Connection, U> + Send + 'query,
    {
        RunQueryDsl::get_result(self, source)
    }

    /// Alias for `load`, useful with commands containing `RETURNING`.
    fn get_results<'query, U: Send>(
        self,
        source: &mut P,
    ) -> impl Future<Output = Result<Vec<U>>> + Send
    where
        Self: LoadQuery<'query, P::Connection, U> + Send + 'query,
    {
        RunQueryDsl::load(self, source)
    }

    /// Add `LIMIT 1` and return a row, or `Error::Query(NotFound)`.
    fn first<'query, U: Send>(self, source: &mut P) -> impl Future<Output = Result<U>> + Send
    where
        Self: LimitDsl + Send,
        diesel::dsl::Limit<Self>: LoadQuery<'query, P::Connection, U> + Send + 'query,
    {
        let query = LimitDsl::limit(self, 1);
        async move {
            query!(
                source,
                conn,
                diesel_async::RunQueryDsl::get_result(query, &mut *conn)
            )
        }
    }
}

// The synchronous RunQueryDsl requires a synchronous connection for boxed SQL.
// Keep AsQuery so method lookup still ignores unrelated types like Arc<AtomicUsize>.
impl<T: diesel::query_builder::AsQuery, P: GetConnection> RunQueryDsl<P> for T {}

/// Save a changeset using one lease for the whole upstream operation.
pub trait SaveChangesDsl<P: GetConnection>: Sized {
    /// Reuse one connection even when the backend needs more than one statement.
    ///
    /// SQLite requires `sqlite-returning` (included in `sqlite-bundled`) and
    /// SQLite 3.35 or later. On MySQL, wrap this call in a transaction to
    /// protect the read after the update from concurrent writers.
    fn save_changes<U: Send>(self, source: &mut P) -> impl Future<Output = Result<U>> + Send
    where
        Self: diesel::associations::Identifiable + Send,
        P::Connection: diesel_async::UpdateAndFetchResults<Self, U>,
    {
        async move {
            query!(
                source,
                conn,
                diesel_async::UpdateAndFetchResults::update_and_fetch(&mut *conn, self)
            )
        }
    }
}

impl<T, P: GetConnection> SaveChangesDsl<P> for T where
    T: diesel_async::SaveChangesDsl<P::Connection>
{
}
