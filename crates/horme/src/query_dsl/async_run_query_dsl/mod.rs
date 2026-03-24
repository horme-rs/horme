//! Async query execution traits for horme
//!
//! This module provides async versions of the query execution traits.

pub(crate) mod utils;

use crate::connection::async_connection::AsyncConnectionCore;
use crate::result::QueryResult;
use futures_util::{stream, StreamExt, TryStreamExt};
use std::future::Future;

/// The traits used by async `QueryDsl`.
///
/// Each trait in this module represents exactly one method from [`RunQueryDsl`].
/// Apps should generally rely on [`RunQueryDsl`] directly, rather than these traits.
/// However, generic code may need to include a where clause that references
/// these traits.
pub mod methods {
    use super::*;
    use crate::backend::Backend;
    use crate::deserialize::FromSqlRow;
    use crate::expression::QueryMetadata;
    use crate::query_builder::{AsQuery, QueryFragment, QueryId};
    use crate::query_dsl::load_dsl::CompatibleType;
    use futures_util::{Future, Stream};

    /// The async `execute` method
    pub trait ExecuteDsl<Conn, DB = <Conn as AsyncConnectionCore>::Backend>
    where
        Conn: AsyncConnectionCore<Backend = DB>,
        DB: Backend,
    {
        /// Execute this command
        fn execute<'conn, 'query>(
            query: Self,
            conn: &'conn mut Conn,
        ) -> Conn::ExecuteFuture<'conn, 'query>
        where
            Self: 'query;
    }

    impl<Conn, DB, T> ExecuteDsl<Conn, DB> for T
    where
        Conn: AsyncConnectionCore<Backend = DB>,
        DB: Backend,
        T: QueryFragment<DB> + QueryId + Send,
    {
        fn execute<'conn, 'query>(
            query: Self,
            conn: &'conn mut Conn,
        ) -> Conn::ExecuteFuture<'conn, 'query>
        where
            Self: 'query,
        {
            conn.execute_returning_count(query)
        }
    }

    /// The async `load` method
    pub trait LoadQuery<'query, Conn: AsyncConnectionCore, U> {
        /// The future returned by [`LoadQuery::internal_load`]
        type LoadFuture<'conn>: Future<Output = QueryResult<Self::Stream<'conn>>> + Send
        where
            Conn: 'conn;

        /// The inner stream returned by [`LoadQuery::internal_load`]
        type Stream<'conn>: Stream<Item = QueryResult<U>> + Send
        where
            Conn: 'conn;

        /// Load this query
        fn internal_load(self, conn: &mut Conn) -> Self::LoadFuture<'_>;
    }

    impl<'query, Conn, DB, T, U, ST> LoadQuery<'query, Conn, U> for T
    where
        Conn: AsyncConnectionCore<Backend = DB>,
        U: Send,
        DB: Backend + 'static,
        T: AsQuery + Send + 'query,
        T::Query: QueryFragment<DB> + QueryId + Send + 'query,
        T::SqlType: CompatibleType<U, DB, SqlType = ST>,
        U: FromSqlRow<ST, DB> + Send + 'static,
        DB: QueryMetadata<T::SqlType>,
        ST: 'static,
    {
        type LoadFuture<'conn>
            = utils::MapOk<Conn::LoadFuture<'conn, 'query>, Self::Stream<'conn>>
        where
            Conn: 'conn;

        type Stream<'conn>
            = stream::Map<
            Conn::Stream<'conn, 'query>,
            fn(QueryResult<Conn::Row<'conn, 'query>>) -> QueryResult<U>,
        >
        where
            Conn: 'conn;

        fn internal_load(self, conn: &mut Conn) -> Self::LoadFuture<'_> {
            utils::MapOk::new(conn.load(self), |stream| {
                stream.map(|row| {
                    U::build_from_row(&row?).map_err(crate::result::Error::DeserializationError)
                })
            })
        }
    }
}

/// The return types produced by the various [`RunQueryDsl`] methods
#[allow(type_alias_bounds)]
pub mod return_futures {
    use crate::query_dsl::async_run_query_dsl::utils;

    use super::methods::LoadQuery;
    use futures_util::stream;
    use std::pin::Pin;

    /// The future returned by [`RunQueryDsl::load`] and [`RunQueryDsl::get_results`]
    pub type LoadFuture<'conn, 'query, Q: LoadQuery<'query, Conn, U>, Conn, U> =
        utils::AndThen<Q::LoadFuture<'conn>, stream::TryCollect<Q::Stream<'conn>, Vec<U>>>;

    /// The future returned by [`RunQueryDsl::get_result`]
    pub type GetResult<'conn, 'query, Q: LoadQuery<'query, Conn, U>, Conn, U> =
        utils::AndThen<Q::LoadFuture<'conn>, utils::LoadNext<Pin<Box<Q::Stream<'conn>>>>>;
}

/// Async methods used to execute queries.
pub trait RunQueryDsl<Conn>: Sized {
    /// Executes the given command, returning the number of rows affected.
    fn execute<'conn, 'query>(self, conn: &'conn mut Conn) -> Conn::ExecuteFuture<'conn, 'query>
    where
        Conn: AsyncConnectionCore + Send,
        Self: methods::ExecuteDsl<Conn> + 'query,
    {
        methods::ExecuteDsl::execute(self, conn)
    }

    /// Executes the given query, returning a [`Vec`] with the returned rows.
    fn load<'query, 'conn, U>(
        self,
        conn: &'conn mut Conn,
    ) -> return_futures::LoadFuture<'conn, 'query, Self, Conn, U>
    where
        U: Send,
        Conn: AsyncConnectionCore,
        Self: methods::LoadQuery<'query, Conn, U> + 'query,
    {
        utils::AndThen::new(self.internal_load(conn), |stream| stream.try_collect())
    }

    /// Executes the given query, returning a [`Stream`] with the returned rows.
    fn load_stream<'conn, 'query, U>(self, conn: &'conn mut Conn) -> Self::LoadFuture<'conn>
    where
        Conn: AsyncConnectionCore,
        U: 'conn,
        Self: methods::LoadQuery<'query, Conn, U> + 'query,
    {
        self.internal_load(conn)
    }

    /// Runs the command, and returns the affected row.
    ///
    /// `Err(NotFound)` will be returned if the query affected 0 rows.
    fn get_result<'query, 'conn, U>(
        self,
        conn: &'conn mut Conn,
    ) -> return_futures::GetResult<'conn, 'query, Self, Conn, U>
    where
        U: Send + 'conn,
        Conn: AsyncConnectionCore,
        Self: methods::LoadQuery<'query, Conn, U> + 'query,
    {
        utils::AndThen::new(self.internal_load(conn), |stream| {
            utils::LoadNext::new(Box::pin(stream))
        })
    }

    /// Runs the command, returning a `Vec` with the affected rows.
    fn get_results<'query, 'conn, U>(
        self,
        conn: &'conn mut Conn,
    ) -> return_futures::LoadFuture<'conn, 'query, Self, Conn, U>
    where
        U: Send,
        Conn: AsyncConnectionCore,
        Self: methods::LoadQuery<'query, Conn, U> + 'query,
    {
        self.load(conn)
    }

    /// Attempts to load a single record.
    ///
    /// This method is equivalent to `.limit(1).get_result()`
    fn first<'query, 'conn, U>(
        self,
        conn: &'conn mut Conn,
    ) -> return_futures::GetResult<'conn, 'query, crate::dsl::Limit<Self>, Conn, U>
    where
        U: Send + 'conn,
        Conn: AsyncConnectionCore,
        Self: crate::query_dsl::methods::LimitDsl,
        crate::dsl::Limit<Self>: methods::LoadQuery<'query, Conn, U> + Send + 'query,
    {
        let limited = crate::query_dsl::methods::LimitDsl::limit(self, 1);
        utils::AndThen::new(methods::LoadQuery::internal_load(limited, conn), |stream| {
            utils::LoadNext::new(Box::pin(stream))
        })
    }
}

// Blanket impl is intentionally omitted to avoid name conflicts with the sync
// RunQueryDsl trait which also has a blanket impl. Users should use the Db
// pool wrapper's inherent methods for async queries, or implement this trait
// for their specific async connection types.
// To use this trait, import it explicitly and implement it:
//   impl<T, Conn: AsyncConnectionCore> RunQueryDsl<Conn> for T {}

/// Sugar for types which implement both `AsChangeset` and `Identifiable`
///
/// On backends which support the `RETURNING` keyword,
/// `foo.save_changes(&conn)` is equivalent to
/// `update(&foo).set(&foo).get_result(&conn)`.
/// On other backends, two queries will be executed.
pub trait SaveChangesDsl<Conn> {
    /// See the trait documentation
    fn save_changes<'life0, 'async_trait, T>(
        self,
        connection: &'life0 mut Conn,
    ) -> impl Future<Output = QueryResult<T>> + Send + 'async_trait
    where
        Self: Sized + crate::associations::Identifiable,
        Conn: UpdateAndFetchResults<Self, T>,
        T: 'async_trait,
        'life0: 'async_trait,
        Self: ::core::marker::Send + 'async_trait,
    {
        connection.update_and_fetch(self)
    }
}

impl<T, Conn> SaveChangesDsl<Conn> for T where
    T: Copy
        + crate::AsChangeset<Target = <T as crate::associations::HasTable>::Table>
        + crate::query_builder::IntoUpdateTarget
{
}

/// A trait defining how to update a record and fetch the updated entry
/// on a certain backend.
pub trait UpdateAndFetchResults<Changes, Output>: AsyncConnectionCore
where
    Changes: crate::associations::Identifiable + crate::associations::HasTable,
{
    /// See the traits documentation.
    fn update_and_fetch<'conn, 'changes>(
        &'conn mut self,
        changeset: Changes,
    ) -> futures_core::future::BoxFuture<'changes, QueryResult<Output>>
    where
        Changes: 'changes,
        'conn: 'changes,
        Self: 'changes;
}
