#![cfg(all(feature = "deadpool", any(feature = "postgres", feature = "mysql")))]

use std::time::Duration;

use diesel::sql_query;
use horme::pool::AsyncDieselConnectionManager;
use horme::pool::deadpool::Pool;
use horme::prelude::*;

diesel::table! {
    horme_users (id) {
        id -> Integer,
        name -> Text,
    }
}

#[derive(Debug, Queryable, Identifiable, AsChangeset, PartialEq)]
#[diesel(table_name = horme_users)]
struct User {
    id: i32,
    name: String,
}

// Each temporary table lives on one physical connection. A leaked lease or
// unexpected reconnect breaks the next operation, even across a rollback.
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

#[cfg(feature = "postgres")]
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

#[cfg(feature = "mysql")]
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
