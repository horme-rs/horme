#![cfg(all(
    any(feature = "deadpool", feature = "bb8"),
    any(feature = "postgres", feature = "mysql")
))]

use std::time::Duration;

use diesel::sql_query;
use horme::pool::AsyncDieselConnectionManager;
#[cfg(feature = "deadpool")]
use horme::pool::deadpool::Pool;
use horme::prelude::*;

diesel::table! {
    horme_users (id) {
        id -> Integer,
        name -> Text,
    }
}

#[derive(Debug, Queryable, Identifiable, Insertable, AsChangeset, PartialEq)]
#[diesel(table_name = horme_users)]
struct User {
    id: i32,
    name: String,
}

// Each temporary table lives on one physical connection. A leaked lease or
// unexpected reconnect breaks the next operation, even across a rollback.
#[cfg(feature = "deadpool")]
macro_rules! database_test {
    ($test:ident, $connection:ty, $url:literal, $db:ident, $insert:block) => {
        #[tokio::test]
        #[ignore = "requires a running database"]
        async fn $test() -> Result<()> {
            let url = std::env::var($url).expect(concat!("set ", $url));
            let manager = AsyncDieselConnectionManager::<$connection>::new(url);
            let pool = Pool::builder(manager)
                .max_size(1)
                .runtime(deadpool::Runtime::Tokio1)
                .wait_timeout(Some(Duration::from_millis(250)))
                .build()
                .unwrap();
            let mut $db = Db::new(pool);
            sql_query("CREATE TEMPORARY TABLE horme_users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
                .execute(&mut $db)
                .await?;
            $insert

            let held = $db.pool().get().await.unwrap();
            let blocked = horme_users::table.first::<User>(&mut $db).await;
            assert!(matches!(blocked, Err(Error::Acquire(_))));
            drop(held);

            let change = User { id: 1, name: "changed".into() };
            let rolled_back = $db.transaction(async |tx| {
                let updated: User = (&change).save_changes(tx).await?;
                assert_eq!(updated, change);
                Err::<(), _>(Error::Query(diesel::result::Error::RollbackTransaction))
            }).await;
            assert!(matches!(rolled_back, Err(Error::Query(diesel::result::Error::RollbackTransaction))));
            assert_eq!(horme_users::table.first::<User>(&mut $db).await?.name, "initial");

            let committed: User = $db.transaction(async |tx| (&change).save_changes(tx).await).await?;
            assert_eq!(committed, change);
            assert_eq!(horme_users::table.first::<User>(&mut $db).await?, change);
            assert_eq!($db.pool().status().available, 1);
            Ok(())
        }
    };
}

#[cfg(all(feature = "deadpool", feature = "postgres"))]
database_test!(
    postgres,
    horme::diesel_async::AsyncPgConnection,
    "HORME_PG_URL",
    db,
    {
        let inserted: User = diesel::insert_into(horme_users::table)
            .values((horme_users::id.eq(1), horme_users::name.eq("initial")))
            .get_result(&mut db)
            .await?;
        assert_eq!(inserted.id, 1);
    }
);

#[cfg(all(feature = "deadpool", feature = "mysql"))]
database_test!(
    mysql,
    horme::diesel_async::AsyncMysqlConnection,
    "HORME_MYSQL_URL",
    db,
    {
        let inserted = diesel::insert_into(horme_users::table)
            .values((horme_users::id.eq(1), horme_users::name.eq("initial")))
            .execute(&mut db)
            .await?;
        assert_eq!(inserted, 1);
    }
);

// Compare physical sessions rather than imposing a latency threshold on CI.
macro_rules! server_checks {
    (
        $db:ident,
        $backend:ty,
        $session:literal,
        $sleep:literal,
        $bind:literal,
        $may_reconnect:literal
    ) => {{
        use diesel::dsl::sql;
        use diesel::sql_types::{BigInt, Integer};
        let session = || diesel::select(sql::<BigInt>($session));
        let before = session().get_result::<i64>(&mut $db).await?;
        sql_query(
            "CREATE TEMPORARY TABLE horme_users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
        )
        .execute(&mut $db)
        .await?;
        let inserted = sql_query($bind)
            .into_boxed::<$backend>()
            .bind::<Integer, _>(1)
            .execute(&mut $db)
            .await?;
        assert_eq!(inserted, 1);
        let mut rows: Vec<_> = (10..15)
            .map(|id| User {
                id,
                name: format!("user {id}"),
            })
            .collect();
        assert_eq!(
            $db.insert_many(horme_users::table, &rows)
                .chunk_size(2)
                .execute()
                .await?,
            5
        );
        $db.with_connection(async |conn| {
            assert_eq!(session().get_result::<i64>(conn).await?, before);
            let extras = horme_users::table.filter(horme_users::id.ge(10));
            assert_eq!(
                extras.order(horme_users::id).load::<User>(conn).await?,
                rows
            );
            assert_eq!(diesel::delete(extras).execute(conn).await?, 5);
            Ok(())
        })
        .await?;
        rows[4].id = 1;
        assert!(
            $db.insert_many(horme_users::table, &rows)
                .chunk_size(2)
                .execute()
                .await
                .is_err()
        );
        assert_eq!(
            horme_users::table
                .count()
                .get_result::<i64>(&mut $db)
                .await?,
            1
        );
        let duplicate = "INSERT INTO horme_users VALUES (1, 'duplicate')";
        let failed = $db
            .transaction(async |tx| {
                sql_query("INSERT INTO horme_users VALUES (2, 'must roll back')")
                    .execute(tx)
                    .await?;
                assert!(sql_query(duplicate).execute(tx).await.is_err());
                Ok::<_, Error>(())
            })
            .await;
        assert!(matches!(
            failed,
            Err(Error::Query(diesel::result::Error::RollbackTransaction))
        ));
        assert_eq!(
            horme_users::table
                .count()
                .get_result::<i64>(&mut $db)
                .await?,
            1
        );

        $db.transaction(async |tx| {
            sql_query("INSERT INTO horme_users VALUES (3, 'kept')")
                .execute(tx)
                .await?;
            let nested = horme::transaction(tx, async |inner| {
                sql_query(duplicate).execute(inner).await?;
                Ok::<_, Error>(())
            })
            .await;
            assert!(nested.is_err());
            assert_eq!(horme_users::table.count().get_result::<i64>(tx).await?, 2);
            Ok::<_, Error>(())
        })
        .await?;
        assert_eq!(
            horme_users::table
                .count()
                .get_result::<i64>(&mut $db)
                .await?,
            2
        );

        assert_eq!(session().get_result::<i64>(&mut $db).await?, before);
        let interrupted = $db
            .transaction(async |tx| {
                sql_query("INSERT INTO horme_users VALUES (4, 'interrupted')")
                    .execute(tx)
                    .await?;
                let timed =
                    tokio::time::timeout(Duration::from_millis(50), sql_query($sleep).execute(tx))
                        .await;
                assert!(timed.is_err());
                Ok::<_, Error>(())
            })
            .await;
        assert!(interrupted.is_err());
        // An interrupted MySQL response can invalidate the connection during
        // rollback. A replacement session cannot see the old temporary table.
        let after = session().get_result::<i64>(&mut $db).await?;
        if after == before {
            assert_eq!(
                horme_users::table
                    .order(horme_users::id)
                    .select(horme_users::id)
                    .load::<i32>(&mut $db)
                    .await?,
                vec![1, 3]
            );
        } else {
            assert!(
                $may_reconnect,
                "unexpected reconnect after a recoverable rollback"
            );
            sql_query(
                "CREATE TEMPORARY TABLE horme_users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
            )
            .execute(&mut $db)
            .await?;
            assert_eq!(
                horme_users::table
                    .count()
                    .get_result::<i64>(&mut $db)
                    .await?,
                0
            );
        }

        let timed = tokio::time::timeout(
            Duration::from_millis(50),
            sql_query($sleep).execute(&mut $db),
        )
        .await;
        assert!(timed.is_err());
        assert_ne!(session().get_result::<i64>(&mut $db).await?, after);
    }};
}

macro_rules! exercise_pools {
    (
        $test:ident,
        $connection:ty,
        $url:literal,
        $backend:ty,
        $session:literal,
        $sleep:literal,
        $bind:literal,
        $may_reconnect:literal
    ) => {
        #[tokio::test]
        #[ignore = "requires a running database"]
        async fn $test() -> Result<()> {
            let url = std::env::var($url).expect(concat!("set ", $url));
            let manager = || AsyncDieselConnectionManager::<$connection>::new(&url);
            #[cfg(feature = "deadpool")]
            {
                let mut db = Db::new(Pool::builder(manager()).max_size(1).build().unwrap());
                server_checks!(db, $backend, $session, $sleep, $bind, $may_reconnect);
            }
            #[cfg(feature = "bb8")]
            {
                let mut db = Db::new(
                    horme::pool::bb8::Pool::builder()
                        .max_size(1)
                        .build(manager())
                        .await
                        .unwrap(),
                );
                server_checks!(db, $backend, $session, $sleep, $bind, $may_reconnect);
            }
            Ok(())
        }
    };
}

#[cfg(feature = "postgres")]
exercise_pools!(
    postgres_errors_and_cancellation,
    horme::diesel_async::AsyncPgConnection,
    "HORME_PG_URL",
    diesel::pg::Pg,
    "pg_backend_pid()::bigint",
    "SELECT pg_sleep(0.3), 1 / (1 - i) FROM generate_series(1, 1) i",
    "INSERT INTO horme_users VALUES ($1, 'initial')",
    false
);

#[cfg(feature = "mysql")]
exercise_pools!(
    mysql_errors_and_cancellation,
    horme::diesel_async::AsyncMysqlConnection,
    "HORME_MYSQL_URL",
    diesel::mysql::Mysql,
    "CAST(CONNECTION_ID() AS SIGNED)",
    "SELECT SLEEP(0.3)",
    "INSERT INTO horme_users VALUES (?, 'initial')",
    true
);
