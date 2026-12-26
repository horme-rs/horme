use std::future::Future;
use std::ops::DerefMut;

use diesel_async::{AsyncConnection, AsyncConnectionCore};

use crate::{Error, Result, TransactionCallback, transaction};

/// Provide a short-lived connection lease when an operation actually runs.
///
/// A pooled provider must return the checkout guard, rather than caching it in
/// itself. Dropping that guard must release the lease. A direct connection
/// returns a borrow and remains owned by its caller.
pub trait GetConnection: Send {
    /// The underlying async connection.
    type Connection: AsyncConnectionCore;
    /// An owned pool checkout or a borrow of an existing connection.
    type Lease<'a>: DerefMut<Target = Self::Connection> + Send
    where
        Self: 'a;

    /// Acquire a lease. Queries call this inside their future, once per operation.
    fn get_mut_conn(&mut self) -> impl Future<Output = Result<Self::Lease<'_>>> + Send;

    /// Insert borrowed rows on one lease, in chunks of up to 100 by default.
    /// Call [`crate::InsertMany::execute`] to run the atomic batch.
    fn insert_many<'a, T, R>(
        &'a mut self,
        table: T,
        rows: &'a [R],
    ) -> crate::InsertMany<'a, Self, T, R>
    where
        Self: Sized,
    {
        crate::InsertMany {
            source: self,
            table,
            rows,
            size: 100,
        }
    }

    /// Discard a checkout when an in-flight buffered query is dropped.
    /// Borrowed connections stay with their owner by default.
    fn discard_query_lease(lease: Self::Lease<'_>) {
        drop(lease);
    }

    /// Release a transaction lease after cancellation, unwinding or failed cleanup.
    ///
    /// Pools that defer validation until the next checkout should detach the
    /// connection here so an idle transaction cannot keep database locks.
    /// The default drops the lease, preserving ownership of borrowed connections.
    fn discard_transaction_lease(lease: Self::Lease<'_>) {
        drop(lease);
    }
}

impl<C: AsyncConnectionCore> GetConnection for C {
    type Connection = C;
    type Lease<'a>
        = &'a mut C
    where
        Self: 'a;

    async fn get_mut_conn(&mut self) -> Result<Self::Lease<'_>> {
        Ok(self)
    }
}

/// A cloneable pool handle that never stores a checked-out connection.
///
/// Clone this handle for concurrent tasks. Pass `&mut db` through ordinary
/// business functions, and pass the callback's connection through transactional
/// business functions. Neither constructing nor cloning `Db` acquires a lease.
#[derive(Clone, Debug)]
pub struct Db<P> {
    pool: P,
}

impl<P> Db<P> {
    /// Wrap an existing pool without acquiring a connection.
    pub fn new(pool: P) -> Self {
        Self { pool }
    }

    /// Access the upstream pool, for example to inspect pool metrics.
    pub fn pool(&self) -> &P {
        &self.pool
    }

    /// Consume the handle and return its upstream pool.
    pub fn into_pool(self) -> P {
        self.pool
    }

    /// Borrow one connection for the callback, without starting a transaction.
    /// The checkout is released before returning and discarded on cancellation.
    pub async fn with_connection<F, T>(&mut self, callback: F) -> Result<T>
    where
        Self: GetConnection,
        for<'r> F: AsyncFnOnce(&'r mut <Self as GetConnection>::Connection) -> Result<T>
            + TransactionCallback<&'r mut <Self as GetConnection>::Connection, Result<T>>
            + Send,
        T: Send,
    {
        let lease = self.get_mut_conn().await?;
        let mut guard = crate::run_query_dsl::QueryLease::<Self>(Some(lease));
        let result = callback(guard.0.as_deref_mut().expect("acquired a lease")).await;
        drop(guard.0.take());
        result
    }

    /// Hold one lease for a complete upstream transaction.
    ///
    /// Use the supplied connection for every operation in the transaction.
    /// Starting another transaction on that connection uses upstream savepoints.
    /// See [`crate::transaction`] for cancellation and rollback behavior.
    pub fn transaction<'a, 'conn, F, T, E>(
        &'conn mut self,
        callback: F,
    ) -> impl Future<Output = std::result::Result<T, E>> + Send + 'conn
    where
        Self: GetConnection,
        <Self as GetConnection>::Connection: AsyncConnection,
        for<'r> F: AsyncFnOnce(&'r mut <Self as GetConnection>::Connection) -> std::result::Result<T, E>
            + TransactionCallback<
                &'r mut <Self as GetConnection>::Connection,
                std::result::Result<T, E>,
            > + Send
            + 'a,
        T: Send + 'a,
        E: From<Error> + From<diesel::result::Error> + Send + 'a,
        'a: 'conn,
    {
        transaction(self, callback)
    }
}

#[cfg(feature = "deadpool")]
impl<C> GetConnection for Db<diesel_async::pooled_connection::deadpool::Pool<C>>
where
    C: diesel_async::pooled_connection::PoolableConnection + 'static,
    diesel_async::pooled_connection::AsyncDieselConnectionManager<C>:
        deadpool::managed::Manager<Type = C, Error = diesel_async::pooled_connection::PoolError>,
{
    type Connection = C;
    type Lease<'a>
        = diesel_async::pooled_connection::deadpool::Object<C>
    where
        Self: 'a;

    fn discard_query_lease(lease: Self::Lease<'_>) {
        drop(deadpool::managed::Object::take(lease));
    }

    fn discard_transaction_lease(lease: Self::Lease<'_>) {
        drop(deadpool::managed::Object::take(lease));
    }

    async fn get_mut_conn(&mut self) -> Result<Self::Lease<'_>> {
        self.pool
            .get()
            .await
            .map_err(|error| Error::Acquire(Box::new(error)))
    }
}

#[cfg(feature = "bb8")]
impl<C> GetConnection for Db<diesel_async::pooled_connection::bb8::Pool<C>>
where
    C: diesel_async::pooled_connection::PoolableConnection + 'static,
    diesel_async::pooled_connection::AsyncDieselConnectionManager<C>:
        bb8::ManageConnection<Connection = C, Error = diesel_async::pooled_connection::PoolError>,
{
    type Connection = C;
    type Lease<'a>
        = diesel_async::pooled_connection::bb8::PooledConnection<'a, C>
    where
        Self: 'a;

    fn discard_query_lease(mut lease: Self::Lease<'_>) {
        // bb8 checks has_broken on return. During unwinding the upstream
        // manager already rejects the connection without touching its state.
        if !std::thread::panicking() {
            use diesel_async::TransactionManager;
            C::TransactionManager::transaction_manager_status_mut(&mut *lease).set_in_error();
        }
    }

    async fn get_mut_conn(&mut self) -> Result<Self::Lease<'_>> {
        self.pool
            .get()
            .await
            .map_err(|error| Error::Acquire(Box::new(error)))
    }
}
