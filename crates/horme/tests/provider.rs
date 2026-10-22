#![cfg(feature = "sqlite")]

use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diesel::{self, sql_query};
use horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper;
use horme::prelude::*;

type Connection = SyncConnectionWrapper<diesel::SqliteConnection>;

// A provider can borrow an existing connection and choose its own lease type.
struct Provider<'a> {
    connection: &'a mut Connection,
    acquired: Arc<AtomicUsize>,
    released: Arc<AtomicUsize>,
}
struct Lease<'a> {
    connection: &'a mut Connection,
    released: Arc<AtomicUsize>,
}
impl Deref for Lease<'_> {
    type Target = Connection;
    fn deref(&self) -> &Self::Target {
        self.connection
    }
}
impl DerefMut for Lease<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.connection
    }
}
impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.released.fetch_add(1, Ordering::SeqCst);
    }
}
impl GetConnection for Provider<'_> {
    type Connection = Connection;
    type Lease<'a>
        = Lease<'a>
    where
        Self: 'a;
    async fn get_mut_conn(&mut self) -> Result<Self::Lease<'_>> {
        self.acquired.fetch_add(1, Ordering::SeqCst);
        Ok(Lease {
            connection: self.connection,
            released: self.released.clone(),
        })
    }
}

#[tokio::test]
async fn custom_borrowing_provider_drops_each_lease_before_returning() {
    let mut connection = Connection::establish(":memory:").await.unwrap();
    let acquired = Arc::new(AtomicUsize::new(0));
    let released = Arc::new(AtomicUsize::new(0));
    let mut provider = Provider {
        connection: &mut connection,
        acquired: acquired.clone(),
        released: released.clone(),
    };

    let mut operation =
        Box::pin(sql_query("CREATE TABLE test (id INTEGER)").execute(&mut provider));
    assert_eq!(acquired.load(Ordering::SeqCst), 0);
    operation.as_mut().await.unwrap();
    // The completed future is still alive; the lease must already be gone.
    assert_eq!(acquired.load(Ordering::SeqCst), 1);
    assert_eq!(released.load(Ordering::SeqCst), 1);
    drop(operation);

    let error = sql_query("invalid SQL")
        .execute(&mut provider)
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Query(_)));
    assert_eq!(acquired.load(Ordering::SeqCst), 2);
    assert_eq!(released.load(Ordering::SeqCst), 2);
}
