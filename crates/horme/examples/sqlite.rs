use diesel::{self, sql_query};
use horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper;
use horme::pool::AsyncDieselConnectionManager;
use horme::pool::deadpool::Pool;
use horme::prelude::*;

diesel::table! {
    users (id) {
        id -> Integer,
        name -> Text,
    }
}

type Connection = SyncConnectionWrapper<diesel::SqliteConnection>;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let manager = AsyncDieselConnectionManager::<Connection>::new(":memory:");
    let pool = Pool::builder(manager).max_size(1).build()?;
    let mut db = Db::new(pool);
    sql_query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&mut db)
        .await?;

    let name = String::from("Sean");
    diesel::insert_into(users::table)
        .values(users::name.eq(&name))
        .execute(&mut db)
        .await?;
    let user: (i32, String) = users::table.first(&mut db).await?;

    let mut another_request = db.clone();
    tokio::task::yield_now().await;
    let available: Vec<(i32, String)> = users::table.load(&mut another_request).await?;
    assert_eq!(available, vec![user.clone()]);

    db.transaction(async |tx| {
        diesel::update(users::table.find(user.0))
            .set(users::name.eq("Tess"))
            .execute(tx)
            .await?;
        let updated: (i32, String) = users::table.find(user.0).first(tx).await?;
        println!("updated inside transaction: {updated:?}");
        Ok::<_, Error>(())
    })
    .await?;
    // Bind user data separately from the generated placeholders.
    let additions = ["Jo", "Sam", "Kim"];
    db.transaction(async |tx| {
        for chunk in additions.chunks(100) {
            let placeholders = vec!["(?)"; chunk.len()].join(",");
            let sql = format!("INSERT INTO users (name) VALUES {placeholders}");
            let mut batch = sql_query(sql).into_boxed::<diesel::sqlite::Sqlite>();
            for name in chunk {
                batch = batch.bind::<diesel::sql_types::Text, _>(*name);
            }
            assert_eq!(batch.execute(tx).await?, chunk.len());
        }
        diesel::update(users::table.filter(users::name.eq_any(additions)))
            .set(users::name.eq("new"))
            .execute(tx)
            .await?;
        Ok::<_, Error>(())
    })
    .await?;

    // Keep related reads together and release before unrelated awaits.
    {
        let mut conn = db.get_mut_conn().await?;
        let newest: (i32, String) = users::table
            .order(users::id.desc())
            .first(&mut *conn)
            .await?;
        let count = users::table.count().get_result::<i64>(&mut *conn).await?;
        assert_eq!(newest.1, "new");
        assert_eq!(count, 4);
    }
    Ok(())
}
