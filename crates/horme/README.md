# Horme

Horme provides a thin execution layer over [Diesel](https://diesel.rs/) and
[Diesel-async](https://docs.rs/diesel-async). Pass a pool handle through your
business functions; acquire a connection only while a query is running.

## Usage

```toml
[dependencies]
diesel = { version = "2.3", default-features = false }
horme = { version = "0.5", features = ["postgres"] }
```

Use Diesel's normal query builder, schema, and `#[diesel(...)]` derives.
Import `horme::prelude::*` for execution. Do not also import another
`RunQueryDsl` or `SaveChangesDsl` trait.

The following complete SQLite example uses `features = ["sqlite-bundled"]`
instead of `postgres`:

```rust
# #[cfg(all(feature = "sqlite", feature = "deadpool"))]
# async fn example() -> Result<(), Box<dyn std::error::Error>> {
use diesel::{self, sql_query};
use horme::{prelude::*, pool::{deadpool::Pool, AsyncDieselConnectionManager}};
use horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper;

diesel::table! {
    users (id) {
        id -> Integer,
        name -> Text,
    }
}

type Connection = SyncConnectionWrapper<diesel::SqliteConnection>;
let manager = AsyncDieselConnectionManager::<Connection>::new(":memory:");
let pool = Pool::builder(manager).max_size(1).build()?;
let mut db = Db::new(pool); // No connection is acquired here.

sql_query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
    .execute(&mut db).await?;

let name = String::from("Sean");
diesel::insert_into(users::table)
    .values(users::name.eq(&name))
    .execute(&mut db).await?;

let user = users::table.first::<(i32, String)>(&mut db).await?;
// The checkout has already been returned, even though db remains in scope.
std::future::ready(()).await; // Other async business work can go here.

db.transaction(async |tx| {
    diesel::update(users::table.find(user.0))
        .set(users::name.eq("Tess"))
        .execute(tx).await?;
    let updated = users::table.find(user.0).first::<(i32, String)>(tx).await?;
    Ok::<_, horme::Error>(updated)
}).await?;
#[derive(Insertable)]
#[diesel(table_name = users)]
struct NewUser<'a> { name: &'a str }

let rows = ["Jo", "Sam", "Kim"].map(|name| NewUser { name });
let inserted = db.insert_many(users::table, &rows).chunk_size(2).execute().await?;
assert_eq!(inserted, 3);

let (latest, count) = db.with_connection(async |conn| {
    let latest = users::table.order(users::id.desc()).first::<(i32, String)>(conn).await?;
    let count = users::table.count().get_result::<i64>(conn).await?;
    Ok((latest, count))
}).await?;
# Ok(())
# }
```

Run the executable example with
`cargo run -p horme --example sqlite --features sqlite-bundled`.

## Connection lifetime

- `Db::new(pool)` stores only the pool. Cloning `Db` clones its pool handle.
- `execute`, `load`, `get_result`, `get`, `get_results`, `first`, and
  `save_changes` acquire exactly one lease inside their future. An unpolled
  future acquires nothing. The lease is dropped before the result is returned,
  on errors, or when that future is dropped.
- `GetConnection` returns a lease implementing `DerefMut`, not a connection
  cached in a request context. Custom providers should follow the same rule.
- Passing `&mut conn` is supported for upstream async connections and existing
  pool checkouts. This borrows the caller's connection; the caller still controls
  its lifetime and pool return.
- Clone `Db` for concurrent tasks. Passing one mutable handle through sequential
  business functions does not hold a connection between their queries.

Business functions can accept `&mut P` with
`P: GetConnection<Connection = YourAsyncConnection>`. The same function then
works with a pool-backed `Db` and a transaction's real connection.

## Choosing a query and a lease

- Use `.order(...).first(...)` when a SELECT can match many rows and you
  need only one. It sets LIMIT 1. `get` and `get_result` preserve the SQL,
  including existing limits, aggregates and writes with RETURNING.
- Use `db.with_connection(async |conn| { ... })` for consecutive queries.
  Pass `conn` to each query to reuse one checkout. The pool gets it back
  when the callback returns, including on errors. Cancelling the callback
  discards the checkout. Keep external I/O outside the callback.
  No transaction is started, so earlier writes can persist after an error.
- `db.insert_many(table, &rows).execute().await?` borrows a slice of
  `Insertable` records and returns the total affected row count. It inserts
  up to 100 rows per statement. Set `.chunk_size(n)` before `.execute()`
  to fit your backend's parameter and payload limits. Zero is invalid.
  An empty slice returns zero without checking out a connection.
  All chunks run on one connection in one transaction. A failed chunk rolls
  back the batch on transactional tables. Inside a transaction, use
  `tx.insert_many(...)` to run the batch under a savepoint. SQLite groups
  adjacent rows with matching column lists and expressions. Rows containing
  only database defaults are inserted individually.
- For a shared change, use a filtered UPDATE.
  Boxed SQL accepts dynamic binds. Custom commands without `AsQuery` can
  use `horme::execute(command, &mut db)`.

The pool manager defaults to Verified, which checks a reused connection with
an extra query. Keep it for early detection of stale connections. Fast skips
the test query and can surface disconnections on the first business query.
To opt in, configure the manager before constructing either pool.

```rust
# #[cfg(all(feature = "sqlite", any(feature = "deadpool", feature = "bb8")))]
# {
use horme::pool::{AsyncDieselConnectionManager, ManagerConfig, RecyclingMethod};
# type Connection = horme::diesel_async::sync_connection_wrapper::SyncConnectionWrapper<diesel::SqliteConnection>;
# let url = ":memory:";
let mut config = ManagerConfig::<Connection>::default();
config.recycling_method = RecyclingMethod::Fast;
let manager = AsyncDieselConnectionManager::new_with_config(url, config);
# let _ = manager;
# }
```

## Transactions and streaming

`db.transaction(async |tx| { ... })` checks out one connection and delegates the
transaction to Diesel-async. Pass `tx` through all nested business calls.
`horme::transaction(&mut provider, callback)` also accepts custom providers or a
direct connection. Nested transactions use upstream savepoints.

Transactions keep their connection throughout the callback, including any
unrelated awaits. A function that reaches for the global pool instead of using
`tx` can still exhaust a small pool. There is no implicit task-local transaction.

Streaming needs a deliberately longer lease. Acquire it explicitly with
`db.get_mut_conn().await?`, then call
`horme::diesel_async::RunQueryDsl::load_stream(query, &mut *lease)`.
Drop the stream before the lease. Streaming is not exposed as an automatically
released buffered query.

Dropping an in-flight buffered query on a pool-backed Db discards its owned
connection. The next checkout can open a new session. This loses session-local
state, including temporary tables and private in-memory SQLite databases.
The server may still finish the SQL. Set both an end-to-end request deadline
and appropriate server timeouts. A pool wait timeout only bounds queueing.
Do not retry writes blindly after a timeout.

On SQLite, the upstream sync wrapper buffers rows even for a stream.
Use a stable unique ordering and keyset pagination to bound memory. Dropping a running blocking operation can
wait for completion and can panic on Tokio's current-thread runtime.

A database error or a dropped in-flight Horme query on the transaction's
connection blocks further Horme SQL on that scope. Returning success then
requests rollback. This protects against PostgreSQL ending an aborted
transaction without committing and against SQLite restarting in autocommit
after a conflict. A rollback failure can supersede the callback error.
`NotFound` still works with `.optional()`. Use `?` to propagate failures.
For an expected conflict, use a backend conflict clause or handle the error
**outside** a nested `horme::transaction` after savepoint rollback.

These checks track calls made through Horme on the supplied connection while
the callback is polled. They cannot intercept direct driver calls, manual
transaction SQL or a new wrapper around that connection. Avoid SQLite
`OR ROLLBACK` and statements that implicitly commit inside managed transactions.

Return a timeout as an error from the transaction callback and await rollback
where possible. Dropping a nested transaction can leave a savepoint open.
If the enclosing Horme transaction finishes with extra transaction levels,
Horme rolls them back to the entry depth and returns an error.

If a transaction future is dropped after checkout, Horme detaches its owned
deadpool connection immediately. This releases idle locks without waiting for
another checkout. The bb8 adapter uses its check on return. For a borrowed
connection or caller-owned checkout, the caller must arrange cleanup before
reuse. Cancellation during commit can leave the outcome unknown.

On MySQL, `save_changes` runs an update followed by a read on the same
connection. Use it inside a transaction on a transactional table when a
concurrent writer must not change the row between those statements.

## Errors and features

`horme::Result<T>` uses `Error::Acquire` for pool errors and `Error::Query` for
Diesel errors. Both retain their original error as the source.
`.await.optional()` converts only `Query(NotFound)` to `None`; it preserves
acquisition and other query failures.

The default feature is `deadpool`. Enable `postgres`, `mysql`, or `sqlite`
for your backend.

For SQLite, `save_changes` and writes that return rows need SQLite 3.35 or
later with Diesel's `RETURNING` support. Choose the feature that matches
your SQLite library.

- `sqlite-bundled` builds SQLite from source and enables `sqlite-returning`.
- `sqlite-returning` enables `RETURNING` with your system SQLite 3.35 or later.
- `sqlite` keeps compatibility with older system libraries. Use `execute` for
  writes and query the row separately inside a transaction if needed.

Enable `bb8` to use its upstream pool instead. Pool configuration, sizes,
timeouts, and metrics remain available through the upstream builders and
`db.pool()`. No backend is required to implement a custom provider.

## Upgrading from 0.4

- A database error or cancelled query on a Horme transaction connection
  marks that scope for rollback even if the callback returns success.
  Use a nested transaction for a recoverable error and handle it after
  the savepoint rolls back.
- Horme's `RunQueryDsl` now applies to Diesel `AsQuery` types. For a custom
  command that implements `ExecuteDsl` without `AsQuery`, call
  `horme::execute(command, &mut db).await?`.
- `sqlite-bundled` now enables SQLite `RETURNING`. Use `sqlite-returning`
  with system SQLite 3.35 or newer, or keep `sqlite` for older libraries.

## Migration from 0.2

Version 0.4 is a breaking replacement of the former Diesel fork.

- Depend on upstream `diesel` and use its schema and derives, including
  `#[diesel(...)]` attributes.
- Replace `use horme::prelude::*` call sites with the new prelude's async
  operations and `horme::Result`.
- Pass `Db` through ordinary business code; pass the supplied connection through
  transactional business code. Remove eager request-scoped checkouts.
- Use upstream `diesel_cli`, `diesel_migrations`, and `diesel_dynamic_schema`
  when needed. Horme no longer maintains copies of them.
- Synchronous calls are replaced by Diesel-async. SQLite uses its upstream
  `SyncConnectionWrapper` to run blocking work off the async executor.

Horme maintains no SQL AST, backend driver, statement cache, schema macro,
migration engine, or connection-pool implementation.
