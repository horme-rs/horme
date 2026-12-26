use std::future::Future;

use diesel::result::Error as QueryError;
use diesel_async::{AsyncConnection, TransactionManager};

use crate::{Error, GetConnection};

/// A bound that makes the future returned by an async callback `Send`.
///
/// This bridge is needed while `AsyncFnOnce::CallOnceFuture` cannot be named on
/// stable Rust. It lets transaction callbacks borrow their connection and
/// outside data without boxing the callback's future.
#[doc(hidden)]
pub trait TransactionCallback<A, R>:
    AsyncFnOnce(A) -> R + FnOnce(A) -> <Self as TransactionCallback<A, R>>::Future
{
    /// The callback's sendable future.
    type Future: Future<Output = R> + Send;
}

impl<F, A, R, Fut> TransactionCallback<A, R> for F
where
    F: AsyncFnOnce(A) -> R + FnOnce(A) -> Fut,
    Fut: Future<Output = R> + Send,
{
    type Future = Fut;
}

// Armed until the upstream transaction has returned and its depth is balanced.
// Dropping a future cannot await a rollback. Give the provider its lease back
// through the discard path in that case, including during unwinding.
struct TransactionLease<'a, P: GetConnection + 'a>(Option<P::Lease<'a>>);

impl<P: GetConnection> Drop for TransactionLease<'_, P> {
    fn drop(&mut self) {
        if let Some(lease) = self.0.take() {
            P::discard_transaction_lease(lease);
        }
    }
}

// Distinguish an error returned by the callback after a successful rollback
// from a failed BEGIN, RELEASE or ROLLBACK that may invalidate the parent.
enum Failure<E> {
    Callback(E),
    Driver(QueryError),
}

impl<E> From<QueryError> for Failure<E> {
    fn from(error: QueryError) -> Self {
        Self::Driver(error)
    }
}

fn depth<C: AsyncConnection>(conn: &mut C) -> diesel::QueryResult<u32> {
    Ok(C::TransactionManager::transaction_manager_status_mut(conn)
        .transaction_depth()?
        .map_or(0, std::num::NonZeroU32::get))
}

/// Run a transaction on one lease from any provider.
///
/// Acquisition, commit, rollback, and savepoints use the upstream pool and
/// Diesel-async implementations. Pass the callback's connection to nested
/// business functions; acquiring from the pool creates another lease.
///
/// A database error or cancellation of a Horme query on the supplied
/// connection makes the current scope rollback-only. Use a nested transaction
/// for a recoverable failure. Direct driver calls bypass this guard.
///
/// A dropped nested transaction can leave a savepoint open. If the upstream
/// operation leaves extra levels, Horme rolls them back to the entry depth and
/// reports an error. Prefer returning a timeout error from the callback so the
/// transaction can complete its normal rollback. If you cancel the transaction
/// future on a direct connection, the caller remains responsible for cleanup.
// Using `async fn` loses the explicit future bound and makes nested borrowed
// callbacks fail with "implementation of Send is not general enough".
#[allow(
    clippy::manual_async_fn,
    reason = "Nested transaction callbacks require the explicit Send + 'conn future bound"
)]
pub fn transaction<'a, 'conn, P, F, T, E>(
    source: &'conn mut P,
    callback: F,
) -> impl Future<Output = std::result::Result<T, E>> + Send + 'conn
where
    P: GetConnection,
    P::Connection: AsyncConnection,
    for<'r> F: AsyncFnOnce(&'r mut P::Connection) -> std::result::Result<T, E>
        + TransactionCallback<&'r mut P::Connection, std::result::Result<T, E>>
        + Send
        + 'a,
    T: Send + 'a,
    E: From<Error> + From<diesel::result::Error> + Send + 'a,
    'a: 'conn,
{
    async move {
        let lease = source.get_mut_conn().await.map_err(E::from)?;
        let mut guard = TransactionLease::<P>(Some(lease));
        let conn = guard.0.as_deref_mut().expect("just acquired a lease");
        let entry = depth(conn)?;
        crate::scope::begin(conn)?;
        let outcome = AsyncConnection::transaction(conn, async move |tx| {
            let key = std::ptr::from_ref(&*tx).addr();
            crate::scope::run(key, callback(tx))
                .await
                .map_err(Failure::Callback)
        })
        .await;
        let clean = !matches!(outcome, Err(Failure::Driver(_)));
        let result = outcome.map_err(|failure| match failure {
            Failure::Callback(error) => error,
            Failure::Driver(error) => error.into(),
        });
        let Ok(mut remaining) = depth(conn) else {
            return Err(result
                .err()
                .unwrap_or_else(|| QueryError::BrokenTransactionManager.into()));
        };
        if remaining == entry {
            if clean {
                crate::scope::finish(conn);
            }
            drop(guard.0.take());
            return result;
        }

        // A commit may have released only a leaked savepoint. Never commit
        // another level here, and never roll back a caller's outer transaction.
        while remaining > entry {
            <P::Connection as AsyncConnection>::TransactionManager::rollback_transaction(conn)
                .await?;
            let next = depth(conn)?;
            if next >= remaining {
                return Err(QueryError::BrokenTransactionManager.into());
            }
            remaining = next;
        }
        if remaining < entry {
            return Err(QueryError::BrokenTransactionManager.into());
        }
        if clean {
            crate::scope::finish(conn);
        }
        drop(guard.0.take());
        Err(result
            .err()
            .unwrap_or_else(|| QueryError::RollbackTransaction.into()))
    }
}
