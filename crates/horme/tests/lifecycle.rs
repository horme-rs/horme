#![cfg(all(feature = "sqlite", feature = "deadpool"))]

use std::time::Duration;

use diesel::{self, sql_query};
use horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper;
use horme::pool::AsyncDieselConnectionManager;
use horme::pool::deadpool::Pool;
use horme::prelude::*;
use tokio::time::timeout;

diesel::table! {
    users (id) {
        id -> Integer,
        name -> Text,
    }
}

#[derive(Debug, Queryable, Selectable, PartialEq, Eq)]
#[cfg_attr(feature = "sqlite-returning", derive(Identifiable, AsChangeset))]
#[diesel(table_name = users)]
struct User {
    id: i32,
    name: String,
}

type Connection = SyncConnectionWrapper<diesel::SqliteConnection>;
type Database = Db<Pool<Connection>>;

fn database(url: &str) -> Database {
    let manager = AsyncDieselConnectionManager::<Connection>::new(url);
    Db::new(
        Pool::builder(manager)
            .max_size(1)
            .runtime(deadpool::Runtime::Tokio1)
            .wait_timeout(Some(Duration::from_secs(1)))
            .build()
            .unwrap(),
    )
}

async fn schema(db: &mut Database) {
    sql_query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE)")
        .execute(db)
        .await
        .unwrap();
}

async fn insert<P: GetConnection<Connection = Connection>>(
    source: &mut P,
    value: &str,
) -> Result<usize> {
    diesel::insert_into(users::table)
        .values(users::name.eq(value))
        .execute(source)
        .await
}

async fn names<P: GetConnection<Connection = Connection>>(source: &mut P) -> Result<Vec<String>> {
    users::table
        .order(users::id)
        .select(users::name)
        .load(source)
        .await
}

#[tokio::test]
async fn handles_and_unpolled_futures_never_checkout_connections() {
    let mut db = database(":memory:");
    let _clone = db.clone();
    assert_eq!(db.pool().status().size, 0);
    drop(sql_query("SELECT 1").execute(&mut db));
    drop(users::table.load::<User>(&mut db));
    drop(users::table.get_result::<User>(&mut db));
    drop(users::table.get::<User>(&mut db));
    drop(users::table.get_results::<User>(&mut db));
    drop(users::table.first::<User>(&mut db));
    drop(db.transaction(async |_tx| Ok::<_, Error>(())));
    assert_eq!(db.pool().status().size, 0);
}

#[tokio::test]
async fn buffered_operations_release_the_connection_before_the_next_await() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let value = String::from("Sean");
    insert(&mut db, &value).await.unwrap();
    assert_eq!(db.pool().status().available, 1);

    let user = users::table
        .select(User::as_select())
        .first(&mut db)
        .await
        .unwrap();
    assert_eq!(user, User { id: 1, name: value });
    assert_eq!(db.pool().status().available, 1);
    let _: User = users::table.get(&mut db).await.unwrap();
    let _: User = users::table.get_result(&mut db).await.unwrap();
    let rows: Vec<User> = users::table.get_results(&mut db).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(db.pool().status().available, 1);

    // Keep both the result and request handle alive during other async work.
    let mut nested_request = db.clone();
    let result = timeout(Duration::from_secs(2), async {
        tokio::task::yield_now().await;
        names(&mut nested_request).await
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(result, vec!["Sean"]);
    assert_eq!(user.id, 1);
}

#[cfg(feature = "sqlite-returning")]
#[tokio::test]
async fn sqlite_save_changes_returns_the_updated_row_and_releases_the_lease() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let mut user: User = diesel::insert_into(users::table)
        .values(users::name.eq("before"))
        .get_result(&mut db)
        .await
        .unwrap();
    user.name = "after".into();
    let updated: User = (&user).save_changes(&mut db).await.unwrap();
    assert_eq!(updated, user);
    assert_eq!(db.pool().status().available, 1);
    assert_eq!(names(&mut db).await.unwrap(), vec!["after"]);
}

#[tokio::test]
async fn query_errors_and_not_found_release_the_lease() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let missing: Option<User> = users::table.first(&mut db).await.optional().unwrap();
    assert_eq!(missing, None);
    assert_eq!(db.pool().status().available, 1);

    let error = sql_query("invalid SQL").execute(&mut db).await.unwrap_err();
    assert!(matches!(error, Error::Query(_)));
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(db.pool().status().available, 1);
    insert(&mut db, "after error").await.unwrap();

    let error = insert(&mut db, "after error").await.unwrap_err();
    assert!(matches!(
        error,
        Error::Query(diesel::result::Error::DatabaseError(..))
    ));
    assert_eq!(names(&mut db).await.unwrap(), vec!["after error"]);
}

#[tokio::test]
async fn direct_connections_and_caller_owned_checkouts_stay_usable() {
    let mut connection = Connection::establish(":memory:").await.unwrap();
    sql_query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE)")
        .execute(&mut connection)
        .await
        .unwrap();
    insert(&mut connection, "direct").await.unwrap();
    assert_eq!(names(&mut connection).await.unwrap(), vec!["direct"]);

    let mut db = database(":memory:");
    schema(&mut db).await;
    let mut checkout = db.pool().get().await.unwrap();
    diesel::insert_into(users::table)
        .values(users::name.eq("checkout"))
        .execute(&mut checkout)
        .await
        .unwrap();
    assert_eq!(names(&mut *checkout).await.unwrap(), vec!["checkout"]);
    assert_eq!(db.pool().status().available, 0);
    drop(checkout);
    assert_eq!(names(&mut db).await.unwrap(), vec!["checkout"]);
}

#[tokio::test]
async fn transaction_reuses_one_lease_and_commits_borrowed_business_data() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let value = String::from("borrowed");
    let result = db
        .transaction(async |tx| {
            insert(tx, &value).await?;
            tokio::task::yield_now().await;
            assert_eq!(names(tx).await?, vec![value.clone()]);
            Ok::<_, Error>(value.len())
        })
        .await
        .unwrap();
    assert_eq!(result, value.len());
    assert_eq!(db.pool().status().size, 1);
    assert_eq!(db.pool().status().available, 1);
    assert_eq!(names(&mut db).await.unwrap(), vec!["borrowed"]);
}

#[tokio::test]
async fn transaction_rolls_back_and_nested_scope_uses_a_savepoint() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let result = db
        .transaction(async |tx| {
            insert(tx, "outer").await?;
            let inner = horme::transaction(tx, async |nested| {
                insert(nested, "inner").await?;
                Err::<(), _>(Error::from(diesel::result::Error::RollbackTransaction))
            })
            .await;
            assert!(matches!(
                inner,
                Err(Error::Query(diesel::result::Error::RollbackTransaction))
            ));
            assert_eq!(names(tx).await?, vec!["outer"]);
            Ok::<_, Error>(())
        })
        .await;
    result.unwrap();
    assert_eq!(names(&mut db).await.unwrap(), vec!["outer"]);

    let error = db
        .transaction(async |tx| {
            insert(tx, "rolled back").await?;
            Err::<(), _>(Error::from(diesel::result::Error::RollbackTransaction))
        })
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        Error::Query(diesel::result::Error::RollbackTransaction)
    ));
    assert_eq!(names(&mut db).await.unwrap(), vec!["outer"]);
    assert_eq!(db.pool().status().available, 1);
}

#[tokio::test]
async fn canceled_checkout_does_not_reserve_a_future_lease() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let held = db.pool().get().await.unwrap();
    let mut blocked = Box::pin(users::table.load::<User>(&mut db));
    assert!(futures_util::poll!(blocked.as_mut()).is_pending());
    drop(blocked);
    drop(held);
    insert(&mut db, "after cancellation").await.unwrap();
    assert_eq!(db.pool().status().available, 1);
}

#[tokio::test]
async fn acquisition_errors_are_distinct_and_optional_preserves_them() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let held = db.pool().get().await.unwrap();
    let result = users::table.first::<User>(&mut db).await.optional();
    let error = result.unwrap_err();
    assert!(matches!(error, Error::Acquire(_)));
    assert!(std::error::Error::source(&error).is_some());
    drop(held);
    assert_eq!(db.pool().status().available, 1);
    assert!(
        users::table
            .first::<User>(&mut db)
            .await
            .optional()
            .unwrap()
            .is_none()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_requests_make_progress_with_one_connection() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let mut tasks = Vec::new();
    for task in 0..8 {
        let mut request = db.clone();
        tasks.push(tokio::spawn(async move {
            for row in 0..4 {
                insert(&mut request, &format!("{task}-{row}"))
                    .await
                    .unwrap();
                tokio::task::yield_now().await;
                let _ = names(&mut request).await.unwrap();
            }
        }));
    }
    timeout(Duration::from_secs(5), async {
        for task in tasks {
            task.await.unwrap();
        }
    })
    .await
    .unwrap();
    assert_eq!(names(&mut db).await.unwrap().len(), 32);
    assert_eq!(db.pool().status().size, 1);
    assert_eq!(db.pool().status().available, 1);
}

#[tokio::test]
async fn canceled_transaction_is_not_reused_with_uncommitted_data() {
    // File storage survives upstream discarding the canceled transaction's connection.
    let directory = tempfile::tempdir().unwrap();
    let filename = directory.path().join("cancellation.sqlite");
    let mut db = database(filename.to_str().unwrap());
    schema(&mut db).await;
    let mut request = db.clone();
    let (ready, started) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        request
            .transaction(async |tx| {
                insert(tx, "must roll back").await?;
                ready.send(()).unwrap();
                std::future::pending::<()>().await;
                Ok::<_, Error>(())
            })
            .await
    });
    timeout(Duration::from_secs(2), started)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(db.pool().status().available, 0);
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());

    // A checkout from db would trigger deadpool recycling and hide an idle
    // transaction still holding SQLite's write lock.
    let mut other = Connection::establish(filename.to_str().unwrap())
        .await
        .unwrap();
    sql_query("PRAGMA busy_timeout = 0")
        .execute(&mut other)
        .await
        .unwrap();
    insert(&mut other, "clean connection").await.unwrap();
    assert_eq!(names(&mut db).await.unwrap(), vec!["clean connection"]);
}

#[tokio::test]
async fn canceled_savepoint_cannot_turn_a_rollback_into_a_successful_commit() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let result = db
        .transaction(async |tx| {
            insert(tx, "outer").await?;
            let (ready, started) = tokio::sync::oneshot::channel();
            let mut inner = Box::pin(horme::transaction(tx, async |nested| {
                insert(nested, "inner").await?;
                ready.send(()).unwrap();
                std::future::pending::<Result<()>>().await
            }));
            tokio::select! {
                signal = started => signal.unwrap(),
                unexpected = &mut inner => panic!("nested transaction returned {unexpected:?}"),
            }
            drop(inner);
            Ok::<_, Error>(())
        })
        .await;
    assert!(matches!(
        result,
        Err(Error::Query(diesel::result::Error::RollbackTransaction))
    ));
    // The in-memory schema also proves the original connection was reusable.
    assert!(names(&mut db).await.unwrap().is_empty());
    insert(&mut db, "next").await.unwrap();
}

#[tokio::test]
async fn cleanup_stops_at_the_callers_transaction_depth() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    db.transaction(async |outer| {
        insert(outer, "kept").await?;
        let result = horme::transaction(outer, async |tx| {
            insert(tx, "discarded").await?;
            // Leave an extra savepoint, just as a cancelled nested callback would.
            use horme::diesel_async::TransactionManager;
            <Connection as AsyncConnection>::TransactionManager::begin_transaction(tx).await?;
            Err::<(), _>(Error::Query(diesel::result::Error::NotFound))
        })
        .await;
        assert!(matches!(
            result,
            Err(Error::Query(diesel::result::Error::NotFound))
        ));
        assert_eq!(names(outer).await?, vec!["kept"]);
        Ok::<_, Error>(())
    })
    .await
    .unwrap();
    assert_eq!(names(&mut db).await.unwrap(), vec!["kept"]);
}

#[tokio::test]
async fn boxed_sql_accepts_dynamic_parameters_and_releases_the_lease() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let mut query = sql_query("INSERT INTO users (name) VALUES (?), (?)")
        .into_boxed::<diesel::sqlite::Sqlite>();
    for value in ["first", "second"] {
        query = query.bind::<diesel::sql_types::Text, _>(value);
    }
    assert_eq!(query.execute(&mut db).await.unwrap(), 2);
    assert_eq!(db.pool().status().available, 1);
    assert_eq!(names(&mut db).await.unwrap(), vec!["first", "second"]);
}

#[tokio::test]
async fn implicit_sqlite_rollback_cannot_leak_follow_up_writes() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let result = db
        .transaction(async |tx| {
            insert(tx, "first").await?;
            let failed = sql_query("INSERT OR ROLLBACK INTO users (name) VALUES ('first')")
                .execute(tx)
                .await;
            assert!(matches!(
                failed,
                Err(Error::Query(diesel::result::Error::DatabaseError(..)))
            ));
            assert!(matches!(
                insert(tx, "must not escape").await,
                Err(Error::Query(diesel::result::Error::RollbackTransaction))
            ));
            assert!(
                horme::transaction(tx, async |_| Ok::<_, Error>(()))
                    .await
                    .is_err()
            );
            Ok::<_, Error>(())
        })
        .await;
    assert!(result.is_err());
    assert!(names(&mut db).await.unwrap().is_empty());
    insert(&mut db, "recovered").await.unwrap();
}

#[tokio::test]
async fn failed_savepoint_cleanup_blocks_outer_writes() {
    let mut db = database(":memory:");
    schema(&mut db).await;
    let result = db
        .transaction(async |tx| {
            insert(tx, "outer").await?;
            let err = horme::transaction(tx, async |nested| {
                sql_query("INSERT OR ROLLBACK INTO users (name) VALUES ('outer')")
                    .execute(nested)
                    .await?;
                Ok::<_, Error>(())
            })
            .await;
            assert!(err.is_err());
            assert!(insert(tx, "escaped").await.is_err());
            Ok::<_, Error>(())
        })
        .await;
    assert!(result.is_err());
    assert!(names(&mut db).await.unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_statement_is_scoped_to_its_connection_and_savepoint() {
    let mut db = database(":memory:");
    let mut independent = database(":memory:");
    schema(&mut db).await;
    schema(&mut independent).await;
    db.transaction(async |tx| {
        assert!(users::table.first::<User>(tx).await.optional()?.is_none());
        insert(tx, "keep").await?;
        let err = horme::transaction(tx, async |nested| {
            assert!(insert(nested, "keep").await.is_err());
            tokio::task::yield_now().await;
            insert(&mut independent, "unrelated").await?;
            Ok::<_, Error>(())
        })
        .await;
        assert!(matches!(
            err,
            Err(Error::Query(diesel::result::Error::RollbackTransaction))
        ));
        insert(tx, "after").await?;
        Ok::<_, Error>(())
    })
    .await
    .unwrap();
    assert_eq!(names(&mut db).await.unwrap(), vec!["keep", "after"]);
    assert_eq!(names(&mut independent).await.unwrap(), vec!["unrelated"]);
}

#[tokio::test]
async fn verified_and_fast_recycling_have_distinct_query_counts() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use diesel::connection::InstrumentationEvent;
    use horme::pool::{ManagerConfig, RecyclingMethod};
    for (method, expected) in [(RecyclingMethod::Verified, 4), (RecyclingMethod::Fast, 2)] {
        let mut config = ManagerConfig::<Connection>::default();
        config.recycling_method = method;
        let manager = AsyncDieselConnectionManager::new_with_config(":memory:", config);
        let mut db = Db::new(Pool::builder(manager).max_size(1).build().unwrap());
        schema(&mut db).await;
        let events = Arc::new(AtomicUsize::new(0));
        let counter = events.clone();
        db.get_mut_conn().await.unwrap().set_instrumentation(
            move |event: InstrumentationEvent<'_>| {
                if matches!(event, InstrumentationEvent::StartQuery { .. }) {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            },
        );
        insert(&mut db, "one").await.unwrap();
        insert(&mut db, "two").await.unwrap();
        assert_eq!(events.load(Ordering::Relaxed), expected);
        let mut lease = db.get_mut_conn().await.unwrap();
        events.store(0, Ordering::Relaxed);
        let first: User = users::table
            .order(users::id)
            .first(&mut *lease)
            .await
            .unwrap();
        assert_eq!(first.name, "one");
        assert_eq!(names(&mut *lease).await.unwrap(), vec!["one", "two"]);
        assert_eq!(events.load(Ordering::Relaxed), 2);
    }
}
