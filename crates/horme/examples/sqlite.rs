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
    #[derive(Insertable)]
    #[diesel(table_name = users)]
    struct NewUser<'a> {
        name: &'a str,
    }
    let additions = ["Jo", "Sam", "Kim"].map(|name| NewUser { name });
    let inserted = db
        .insert_many(users::table, &additions)
        .chunk_size(2)
        .execute()
        .await?;
    assert_eq!(inserted, additions.len());

    let (newest, count) = db
        .with_connection(async |conn| {
            let newest: (i32, String) = users::table.order(users::id.desc()).first(conn).await?;
            let count = users::table.count().get_result::<i64>(conn).await?;
            Ok((newest, count))
        })
        .await?;
    assert_eq!(newest.1, "Kim");
    assert_eq!(count, 4);
    Ok(())
}
