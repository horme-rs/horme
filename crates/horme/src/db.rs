//! Pool-backed database handle with auto-acquire/release semantics
//!
//! The [`Db`] wrapper holds a connection pool and automatically acquires a
//! connection for each query, releasing it immediately after the query completes.
//! This prevents connections from being held across `.await` points unnecessarily.
//!
//! # Example
//!
//! ```rust,ignore
//! use horme::prelude::*;
//! use horme::db::{Db, DbRunQueryDsl};
//!
//! // Setup
//! let db = Db::<AsyncPgConnection>::new(pool);
//!
//! // Each query auto-acquires a connection, executes, and releases it
//! let user = users::table.find(1).first::<User>(&db).await?;
//!
//! slow_network_call().await;  // No connection held!
//!
//! let posts = posts::table
//!     .filter(posts::user_id.eq(user.id))
//!     .load::<Post>(&db)
//!     .await?;
//!
//! // Transactions hold a connection for their duration (required by DB)
//! db.transaction(|conn| Box::pin(async move {
//!     horme::insert_into(orders).values(&new_order).execute(conn).await?;
//!     Ok(())
//! })).await?;
//! ```

use crate::backend::Backend;
use crate::connection::async_connection::{AsyncConnection, AsyncConnectionCore};
use crate::deserialize::FromSqlRow;
use crate::expression::QueryMetadata;
use crate::pooled_connection::PoolableConnection;
use crate::query_builder::{AsQuery, QueryFragment, QueryId};
use crate::query_dsl::load_dsl::CompatibleType;
use crate::result::QueryResult;
use futures_core::future::BoxFuture;
use futures_util::{StreamExt, TryStreamExt};
use std::future::Future;

#[cfg(feature = "deadpool")]
use crate::pooled_connection::deadpool;

fn pool_error(e: impl std::fmt::Display) -> crate::result::Error {
    crate::result::Error::DatabaseError(
        crate::result::DatabaseErrorKind::Unknown,
        Box::new(e.to_string()),
    )
}

/// A pool-backed database handle.
///
/// Each query automatically acquires a connection from the pool,
/// executes, and returns it. This prevents connections from being
/// held across `.await` points unnecessarily.
///
/// Use [`DbRunQueryDsl`] to call `.load(&db)`, `.execute(&db)`, etc.
/// directly on query builder types.
///
/// ```text
/// Before (raw conn):
/// |--- acquire ---- query1 ---- slow_io (idle!) ---- query2 ---- release ---|
/// |<========================= connection occupied ===========================>|
///
/// After (Db wrapper):
/// |-- acquire-query1-release --|-- slow_io (no conn) --|-- acquire-query2-release --|
/// |<== occupied ==>|                                    |<== occupied ==>|
/// ```
#[cfg(feature = "deadpool")]
pub struct Db<C: PoolableConnection + 'static> {
    pool: deadpool::Pool<C>,
}

#[cfg(feature = "deadpool")]
impl<C: PoolableConnection + 'static> Clone for Db<C> {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
        }
    }
}

#[cfg(feature = "deadpool")]
impl<C: PoolableConnection + 'static> std::fmt::Debug for Db<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db")
            .field("pool_status", &self.pool.status())
            .finish()
    }
}

#[cfg(feature = "deadpool")]
impl<C> Db<C>
where
    C: PoolableConnection + 'static,
{
    /// Create a new `Db` from a deadpool pool.
    pub fn new(pool: deadpool::Pool<C>) -> Self {
        Self { pool }
    }

    /// Run a closure with a connection from the pool.
    ///
    /// Acquires a connection, passes it to the closure, and releases it
    /// when the closure's future completes.
    pub async fn run<'a, R, F>(&self, f: F) -> QueryResult<R>
    where
        F: for<'r> FnOnce(&'r mut C) -> BoxFuture<'r, QueryResult<R>> + Send + 'a,
        R: Send + 'a,
    {
        let mut conn = self.pool.get().await.map_err(pool_error)?;
        f(&mut conn).await
    }

    /// Execute a transaction: acquire → begin → execute → commit/rollback → release.
    ///
    /// The connection is held for the entire transaction duration
    /// (this is a database requirement).
    pub async fn transaction<'a, R, E, F>(&self, f: F) -> Result<R, E>
    where
        F: for<'r> FnOnce(&'r mut C) -> BoxFuture<'r, Result<R, E>> + Send + 'a,
        E: From<crate::result::Error> + Send + 'a,
        R: Send + 'a,
    {
        let mut conn = self.pool.get().await.map_err(|e| {
            crate::result::Error::DatabaseError(
                crate::result::DatabaseErrorKind::Unknown,
                Box::new(e.to_string()),
            )
        })?;
        use scoped_futures::ScopedFutureExt;
        conn.transaction(|conn| f(conn).scope_boxed()).await
    }

    /// Get a reference to the underlying pool.
    pub fn pool(&self) -> &deadpool::Pool<C> {
        &self.pool
    }

    /// Acquire a connection, execute `source`, collect into `Vec<U>`, release.
    async fn load_internal<T, U, DB, ST>(
        &self,
        source: T,
    ) -> QueryResult<Vec<U>>
    where
        C: AsyncConnectionCore<Backend = DB>,
        T: AsQuery + Send,
        T::Query: QueryFragment<DB> + QueryId + Send,
        T::SqlType: CompatibleType<U, DB, SqlType = ST>,
        DB: Backend + QueryMetadata<T::SqlType> + 'static,
        U: FromSqlRow<ST, DB> + Send + 'static,
        ST: 'static,
    {
        let mut conn = self.pool.get().await.map_err(pool_error)?;
        let conn: &mut C = &mut *conn;
        let stream = conn.load(source).await?;
        stream
            .map(|row| U::build_from_row(&row?).map_err(crate::result::Error::DeserializationError))
            .try_collect()
            .await
    }

    /// Acquire a connection, execute `source`, return affected row count, release.
    async fn execute_internal<T, DB>(
        &self,
        source: T,
    ) -> QueryResult<usize>
    where
        C: AsyncConnectionCore<Backend = DB>,
        T: QueryFragment<DB> + QueryId + Send,
        DB: Backend,
    {
        let mut conn = self.pool.get().await.map_err(pool_error)?;
        let conn: &mut C = &mut *conn;
        conn.execute_returning_count(source).await
    }
}

/// Query execution methods for pool-backed [`Db`] handles.
///
/// This trait enables calling `.load(&db)`, `.execute(&db)`, `.get_result(&db)`,
/// and `.first(&db)` directly on query builder types. Each call automatically
/// acquires a connection from the pool, executes the query, and releases the
/// connection.
///
/// Import this trait to use the pool-based query syntax:
///
/// ```rust,ignore
/// use horme::db::DbRunQueryDsl;
///
/// let users = users::table.load::<User>(&db).await?;
/// let count = diesel::insert_into(users::table)
///     .values(name.eq("Ruby"))
///     .execute(&db)
///     .await?;
/// ```
///
/// The argument type `&Db<C>` is distinct from `&mut Conn`, so there is
/// **no ambiguity** with the sync or async `RunQueryDsl` traits.
#[cfg(feature = "deadpool")]
pub trait DbRunQueryDsl<C: PoolableConnection + 'static>: Sized {
    /// Executes the given command, returning the number of rows affected.
    fn execute(self, db: &Db<C>) -> impl Future<Output = QueryResult<usize>> + Send
    where
        C: AsyncConnectionCore,
        Self: QueryFragment<<C as AsyncConnectionCore>::Backend> + QueryId + Send,
    {
        db.execute_internal(self)
    }

    /// Executes the given query, returning a [`Vec`] with the returned rows.
    fn load<U>(self, db: &Db<C>) -> impl Future<Output = QueryResult<Vec<U>>> + Send
    where
        C: AsyncConnectionCore,
        U: Send + 'static,
        Self: AsQuery + Send,
        Self::Query: QueryFragment<<C as AsyncConnectionCore>::Backend> + QueryId + Send,
        Self::SqlType: CompatibleType<U, <C as AsyncConnectionCore>::Backend>,
        <Self::SqlType as CompatibleType<U, <C as AsyncConnectionCore>::Backend>>::SqlType: 'static,
        U: FromSqlRow<
            <Self::SqlType as CompatibleType<U, <C as AsyncConnectionCore>::Backend>>::SqlType,
            <C as AsyncConnectionCore>::Backend,
        >,
        <C as AsyncConnectionCore>::Backend:
            QueryMetadata<Self::SqlType> + 'static,
    {
        db.load_internal(self)
    }

    /// Runs the command, and returns the affected row.
    ///
    /// `Err(NotFound)` will be returned if the query affected 0 rows.
    fn get_result<U>(self, db: &Db<C>) -> impl Future<Output = QueryResult<U>> + Send
    where
        C: AsyncConnectionCore,
        U: Send + 'static,
        Self: AsQuery + Send,
        Self::Query: QueryFragment<<C as AsyncConnectionCore>::Backend> + QueryId + Send,
        Self::SqlType: CompatibleType<U, <C as AsyncConnectionCore>::Backend>,
        <Self::SqlType as CompatibleType<U, <C as AsyncConnectionCore>::Backend>>::SqlType: 'static,
        U: FromSqlRow<
            <Self::SqlType as CompatibleType<U, <C as AsyncConnectionCore>::Backend>>::SqlType,
            <C as AsyncConnectionCore>::Backend,
        >,
        <C as AsyncConnectionCore>::Backend:
            QueryMetadata<Self::SqlType> + 'static,
    {
        async move {
            let mut results = DbRunQueryDsl::load::<U>(self, db).await?;
            results
                .pop()
                .ok_or(crate::result::Error::NotFound)
        }
    }

    /// Attempts to load a single record (equivalent to `.limit(1).get_result()`).
    fn first<U>(self, db: &Db<C>) -> impl Future<Output = QueryResult<U>> + Send
    where
        C: AsyncConnectionCore,
        U: Send + 'static,
        Self: crate::query_dsl::methods::LimitDsl,
        crate::dsl::Limit<Self>: AsQuery + Send,
        <crate::dsl::Limit<Self> as AsQuery>::Query:
            QueryFragment<<C as AsyncConnectionCore>::Backend> + QueryId + Send,
        <crate::dsl::Limit<Self> as AsQuery>::SqlType:
            CompatibleType<U, <C as AsyncConnectionCore>::Backend>,
        <<crate::dsl::Limit<Self> as AsQuery>::SqlType as CompatibleType<
            U,
            <C as AsyncConnectionCore>::Backend,
        >>::SqlType: 'static,
        U: FromSqlRow<
            <<crate::dsl::Limit<Self> as AsQuery>::SqlType as CompatibleType<
                U,
                <C as AsyncConnectionCore>::Backend,
            >>::SqlType,
            <C as AsyncConnectionCore>::Backend,
        >,
        <C as AsyncConnectionCore>::Backend:
            QueryMetadata<<crate::dsl::Limit<Self> as AsQuery>::SqlType> + 'static,
    {
        crate::query_dsl::methods::LimitDsl::limit(self, 1).get_result(db)
    }
}

/// Blanket implementation: all query types get pool-based execution for free.
#[cfg(feature = "deadpool")]
impl<T, C: PoolableConnection + 'static> DbRunQueryDsl<C> for T {}
