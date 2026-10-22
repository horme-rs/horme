#![cfg(all(feature = "sqlite", feature = "bb8"))]

use std::time::Duration;

use diesel::{self, sql_query};
use horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper;
use horme::pool::AsyncDieselConnectionManager;
use horme::pool::bb8::Pool;
use horme::prelude::*;

diesel::table! {
    items (id) { id -> Integer, }
}
type Connection = SyncConnectionWrapper<diesel::SqliteConnection>;

async fn database(url: &str) -> Db<Pool<Connection>> {
    let manager = AsyncDieselConnectionManager::<Connection>::new(url);
    let pool = Pool::builder()
        .max_size(1)
        .connection_timeout(Duration::from_millis(100))
        .build(manager)
        .await
        .unwrap();
    let mut db = Db::new(pool);
    sql_query("CREATE TABLE items (id INTEGER PRIMARY KEY)")
        .execute(&mut db)
        .await
        .unwrap();
    db
}

#[tokio::test]
async fn bb8_releases_queries_and_reuses_transactions() {
    let mut db = database(":memory:").await;
    diesel::insert_into(items::table)
        .values(items::id.eq(1))
        .execute(&mut db)
        .await
        .unwrap();
    let mut other = db.clone();
    assert_eq!(
        items::table
            .select(items::id)
            .load::<i32>(&mut other)
            .await
            .unwrap(),
        vec![1]
    );
    db.transaction(async |tx| {
        diesel::insert_into(items::table)
            .values(items::id.eq(2))
            .execute(tx)
            .await?;
        assert_eq!(
            items::table.select(items::id).load::<i32>(tx).await?,
            vec![1, 2]
        );
        Ok::<_, Error>(())
    })
    .await
    .unwrap();

    // A caller-owned bb8 guard borrows its pool; it does not require 'static.
    let pool = db.pool().clone();
    let mut held = pool.get().await.unwrap();
    let rows = items::table
        .select(items::id)
        .load::<i32>(&mut held)
        .await
        .unwrap();
    assert_eq!(rows, vec![1, 2]);
    assert_eq!(db.pool().state().idle_connections, 0);
    assert!(matches!(
        items::table.select(items::id).first::<i32>(&mut db).await,
        Err(Error::Acquire(_))
    ));
    drop(held);
    assert_eq!(
        items::table
            .count()
            .get_result::<i64>(&mut db)
            .await
            .unwrap(),
        2
    );
}

#[tokio::test]
async fn bb8_discards_a_canceled_transaction_before_reuse() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("bb8.sqlite");
    let mut db = database(path.to_str().unwrap()).await;
    let mut request = db.clone();
    let (ready, started) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        request
            .transaction(async |tx| {
                diesel::insert_into(items::table)
                    .values(items::id.eq(1))
                    .execute(tx)
                    .await?;
                ready.send(()).unwrap();
                std::future::pending::<()>().await;
                Ok::<_, Error>(())
            })
            .await
    });
    tokio::time::timeout(Duration::from_secs(2), started)
        .await
        .unwrap()
        .unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    let count = items::table
        .count()
        .get_result::<i64>(&mut db)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
