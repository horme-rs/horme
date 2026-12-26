#![cfg(all(feature = "sqlite", feature = "deadpool"))]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diesel::connection::InstrumentationEvent;
use diesel::sql_query;
use horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper;
use horme::pool::AsyncDieselConnectionManager;
use horme::pool::deadpool::Pool;
use horme::prelude::*;

diesel::table! {
    people (id) {
        id -> Integer,
        name -> Text,
    }
}
type Conn = SyncConnectionWrapper<diesel::SqliteConnection>;

#[derive(Insertable)]
#[diesel(table_name = people)]
struct Person<'a> {
    name: &'a str,
}

fn database() -> Db<Pool<Conn>> {
    let manager = AsyncDieselConnectionManager::<Conn>::new(":memory:");
    Db::new(Pool::builder(manager).max_size(1).build().unwrap())
}

async fn setup() -> Result<Db<Pool<Conn>>> {
    let mut db = database();
    sql_query(
        "CREATE TABLE people(id INTEGER PRIMARY KEY, name TEXT UNIQUE NOT NULL DEFAULT 'missing')",
    )
    .execute(&mut db)
    .await?;
    Ok(db)
}

#[tokio::test]
async fn batch_is_lazy_and_validates_before_acquiring() {
    let mut db = database();
    let rows = [Person { name: "unused" }];
    fn assert_send(_: impl Future + Send) {}
    assert_send(db.insert_many(people::table, &rows).execute());
    assert_send(db.with_connection(async |_| Ok(())));
    assert_eq!(
        db.insert_many(people::table, &rows[..0])
            .execute()
            .await
            .unwrap(),
        0
    );
    assert!(matches!(
        db.insert_many(people::table, &rows)
            .chunk_size(0)
            .execute()
            .await,
        Err(Error::Query(diesel::result::Error::QueryBuilderError(_)))
    ));
    assert_eq!(db.pool().status().size, 0);
}

#[tokio::test]
async fn batch_uses_the_requested_chunk_size_and_borrowed_values() -> Result<()> {
    let mut db = setup().await?;
    let inserts = Arc::new(AtomicUsize::new(0));
    let count = inserts.clone();
    db.get_mut_conn()
        .await?
        .set_instrumentation(move |event: InstrumentationEvent<'_>| {
            if let InstrumentationEvent::StartQuery { query, .. } = event
                && query.to_string().starts_with("INSERT")
            {
                count.fetch_add(1, Ordering::Relaxed);
            }
        });
    let name = String::from("O'Reilly");
    let rows = ["a", &name, "b", "c", "d"].map(|name| Person { name });
    assert_eq!(
        db.insert_many(people::table, &rows)
            .chunk_size(2)
            .execute()
            .await?,
        5
    );
    assert_eq!(inserts.load(Ordering::Relaxed), 3);
    assert_eq!(db.pool().status().available, 1);
    let names = people::table
        .order(people::id)
        .select(people::name)
        .load::<String>(&mut db)
        .await?;
    assert_eq!(names, vec!["a", "O'Reilly", "b", "c", "d"]);

    inserts.store(0, Ordering::Relaxed);
    let names: Vec<_> = (0..101).map(|i| i.to_string()).collect();
    let rows: Vec<_> = names.iter().map(|name| Person { name }).collect();
    assert_eq!(db.insert_many(people::table, &rows).execute().await?, 101);
    assert_eq!(inserts.load(Ordering::Relaxed), 2);
    Ok(())
}

#[tokio::test]
async fn duplicate_in_later_chunk_rolls_back_only_the_batch() -> Result<()> {
    let mut db = setup().await?;
    let rows = ["first", "second", "first"].map(|name| Person { name });
    assert!(
        db.insert_many(people::table, &rows)
            .chunk_size(2)
            .execute()
            .await
            .is_err()
    );
    assert_eq!(people::table.count().get_result::<i64>(&mut db).await?, 0);
    db.transaction(async |tx| {
        sql_query("INSERT INTO people(name) VALUES ('kept')")
            .execute(tx)
            .await?;
        assert!(
            tx.insert_many(people::table, &rows)
                .chunk_size(2)
                .execute()
                .await
                .is_err()
        );
        assert_eq!(people::table.count().get_result::<i64>(tx).await?, 1);
        Ok::<_, Error>(())
    })
    .await?;
    assert_eq!(
        people::table
            .select(people::name)
            .first::<String>(&mut db)
            .await?,
        "kept"
    );
    Ok(())
}

#[tokio::test]
async fn sqlite_omitted_columns_keep_database_defaults() -> Result<()> {
    #[derive(Insertable)]
    #[diesel(table_name = people)]
    struct Optional<'a> {
        name: Option<&'a str>,
    }
    let mut db = setup().await?;
    let rows = [Some("a"), None, Some("b")].map(|name| Optional { name });
    assert_eq!(db.insert_many(people::table, &rows).execute().await?, 3);
    assert_eq!(
        people::table
            .order(people::id)
            .select(people::name)
            .load::<String>(&mut db)
            .await?,
        vec!["a", "missing", "b"]
    );
    Ok(())
}

#[tokio::test]
async fn scoped_connection_releases_on_success_and_error_without_rollback() -> Result<()> {
    let mut db = setup().await?;
    let pool = db.pool().clone();
    let name = String::from("borrowed");
    let failed = db
        .with_connection(async |conn| {
            assert_eq!(pool.status().available, 0);
            diesel::insert_into(people::table)
                .values(people::name.eq(&name))
                .execute(conn)
                .await?;
            tokio::task::yield_now().await;
            Err::<(), _>(Error::Query(diesel::result::Error::NotFound))
        })
        .await;
    assert!(matches!(
        failed,
        Err(Error::Query(diesel::result::Error::NotFound))
    ));
    assert_eq!(pool.status().available, 1);
    let found = db
        .with_connection(async |conn| {
            let first = people::table
                .select(people::name)
                .first::<String>(conn)
                .await?;
            assert_eq!(people::table.count().get_result::<i64>(conn).await?, 1);
            Ok(first)
        })
        .await?;
    assert_eq!(found, name);
    assert_eq!(pool.status().available, 1);
    Ok(())
}

#[tokio::test]
async fn dropping_callback_discards_the_owned_checkout() -> Result<()> {
    let mut db = setup().await?;
    let pool = db.pool().clone();
    let (ready, started) = tokio::sync::oneshot::channel();
    let mut scope = Box::pin(db.with_connection(async |_| {
        ready.send(()).unwrap();
        std::future::pending::<Result<()>>().await
    }));
    tokio::select! {
        signal = started => signal.unwrap(),
        returned = &mut scope => panic!("scope returned {returned:?}"),
    }
    assert_eq!(pool.status().available, 0);
    drop(scope);
    assert_eq!(pool.status().size, 0);
    db.with_connection(async |_| Ok(())).await
}
