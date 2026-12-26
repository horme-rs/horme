# Horme

Horme is a thin business execution layer over upstream Diesel and Diesel-async.
It acquires a connection inside each query's future and releases the pool lease
before returning the buffered result. Keeping a request's `Db` handle alive
across other async work does not keep a connection checked out.

```rust,ignore
use horme::prelude::*;

let mut db = Db::new(pool);
let user = users.find(id).first::<User>(&mut db).await?;
call_remote_service().await?;
diesel::update(users.find(id))
    .set(name.eq(new_name))
    .execute(&mut db).await?;
```

- `GetConnection` supplies short-lived leases; real async connections also work.
- `Db` supports upstream deadpool and bb8 pools, retaining their configuration.
- Transactions reuse one connection throughout their callback and nested calls.
- PostgreSQL, MySQL, and SQLite use upstream drivers and query types.
- Query builders, derives, CLI, migrations, and statement caches are maintained
  upstream. The previous Horme fork has been removed in version 0.4.

See the [crate guide](crates/horme/README.md) for installation, complete examples,
transaction and streaming rules, and migration from 0.2.

Run the [SQLite example](crates/horme/examples/sqlite.rs):

```text
cargo run -p horme --example sqlite --features sqlite-bundled
```

See the [query and pool guide](crates/horme/README.md#choosing-a-query-and-a-lease)
for bounded reads, batching and recycling options. Run the
[execution benchmarks](CONTRIBUTING.md#execution-benchmarks) to compare
throughput and tail latency on your database.

See [CONTRIBUTING.md](CONTRIBUTING.md) for checks, integration tests, and
the tag-based crates.io / GitHub Release process.
