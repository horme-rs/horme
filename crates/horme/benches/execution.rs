//! Compare buffered execution paths on the same runtime and warmed sessions.
//! Use disposable databases. All tables are local to one connection.
use std::sync::Arc;
use std::time::{Duration, Instant};

use diesel::sql_types::Integer;
use diesel::{IntoSql, sql_query};
use horme::diesel_async as da;
use horme::pool::{
    AsyncDieselConnectionManager as Manager, ManagerConfig, RecyclingMethod, bb8, deadpool,
};
use horme::prelude::*;

diesel::table! {
    bench_rows (id) { id -> Integer, }
}

fn report(backend: &str, case: &str, mut samples: Vec<Duration>, elapsed: Duration) {
    samples.sort_unstable();
    let n = samples.len();
    let percentile = |p: usize| samples[(n * p).div_ceil(1000) - 1].as_secs_f64() * 1e6;
    println!(
        "{backend},{case},{n},{:.2},{:.2},{:.2},{:.2},{:.2},{:.0}",
        percentile(500),
        percentile(950),
        percentile(990),
        percentile(999),
        percentile(1000),
        n as f64 / elapsed.as_secs_f64()
    );
}

// Rotate order each iteration. Exclude setup, warm-up and validation.
macro_rules! compare {
    ($backend:expr, $n:expr, $left:expr, $a:block, $right:expr, $b:block) => {{
        let mut results = [Vec::with_capacity($n), Vec::with_capacity($n)];
        for i in 0..($n + 10) {
            for side in [i % 2, 1 - i % 2] {
                let start = Instant::now();
                if side == 0 $a else $b
                if i >= 10 { results[side].push(start.elapsed()); }
            }
        }
        for (name, samples) in [$left, $right].into_iter().zip(results) {
            let elapsed = samples.iter().sum();
            report($backend, name, samples, elapsed);
        }
    }};
}

macro_rules! select_one {
    ($conn:expr) => {
        assert_eq!(
            diesel::select(1_i32.into_sql::<Integer>())
                .get_result::<i32>($conn)
                .await
                .unwrap(),
            1
        )
    };
}

macro_rules! contention {
    ($backend:expr, $pool:expr, $size:expr, $name:expr) => {{
        let db = Db::new($pool);
        let mut warm = Vec::new();
        for _ in 0..$size {
            let mut conn = db.pool().get().await.unwrap();
            select_one!(&mut *conn);
            warm.push(conn);
        }
        drop(warm);
        let gate = Arc::new(tokio::sync::Barrier::new(17));
        let mut jobs = Vec::new();
        for _ in 0..16 {
            let mut worker = db.clone();
            let barrier = gate.clone();
            jobs.push(tokio::spawn(async move {
                let mut samples = Vec::with_capacity(125);
                barrier.wait().await;
                for _ in 0..125 {
                    let start = Instant::now();
                    let mut lease = worker.get_mut_conn().await.unwrap();
                    let acquired = Instant::now();
                    select_one!(&mut *lease);
                    drop(lease);
                    let done = Instant::now();
                    samples.push([acquired - start, done - acquired, done - start]);
                }
                samples
            }));
        }
        let start = Instant::now();
        gate.wait().await;
        let mut samples = Vec::with_capacity(2000);
        for job in jobs {
            samples.extend(job.await.unwrap());
        }
        let elapsed = start.elapsed();
        for (i, phase) in ["checkout", "held", "total"].into_iter().enumerate() {
            report(
                $backend,
                &format!("{}_16x{}_{}", $name, $size, phase),
                samples.iter().map(|s| s[i]).collect(),
                elapsed,
            );
        }
    }};
}

macro_rules! pool_cases {
    ($backend:expr, $connection:ty, $url:expr) => {{
        for fast in [false, true] {
            let mode = if fast { "fast" } else { "verified" };
            let manager = || {
                let mut config = ManagerConfig::<$connection>::default();
                if fast {
                    config.recycling_method = RecyclingMethod::Fast;
                }
                Manager::new_with_config($url, config)
            };
            let mut db = Db::new(
                deadpool::Pool::builder(manager())
                    .max_size(1)
                    .build()
                    .unwrap(),
            );
            compare!(
                $backend,
                100,
                &format!("{mode}_8_auto"),
                {
                    for _ in 0..8 {
                        select_one!(&mut db);
                    }
                },
                &format!("{mode}_8_held"),
                {
                    let mut conn = db.get_mut_conn().await.unwrap();
                    for _ in 0..8 {
                        select_one!(&mut *conn);
                    }
                }
            );
            for size in [1_usize, 4] {
                let pool = deadpool::Pool::builder(manager())
                    .max_size(size)
                    .build()
                    .unwrap();
                contention!($backend, pool, size, format!("deadpool_{mode}"));
                let pool = bb8::Pool::builder()
                    .max_size(size as u32)
                    .build(manager())
                    .await
                    .unwrap();
                contention!($backend, pool, size, format!("bb8_{mode}"));
            }
        }
    }};
}

// Keep both write paths inside an explicit transaction. Bind values in
// both cases. Only placeholder syntax differs across backends.
macro_rules! writes {
    ($backend:expr, $conn:ident, $dialect:ty, $parameter:expr) => {{
        let placeholders = (1..=32).map($parameter).collect::<Vec<_>>().join(",");
        let sql = format!("INSERT INTO bench_rows (id) VALUES {placeholders}");
        let mut results = [Vec::new(), Vec::new()];
        for i in 0..55 {
            for side in [i % 2, 1 - i % 2] {
                diesel::delete(bench_rows::table)
                    .execute(&mut $conn)
                    .await
                    .unwrap();
                let start = Instant::now();
                horme::transaction(&mut $conn, async |tx| {
                    if side == 0 {
                        for id in 1..=32 {
                            diesel::insert_into(bench_rows::table)
                                .values(bench_rows::id.eq(id))
                                .execute(tx)
                                .await?;
                        }
                    } else {
                        let mut query = sql_query(&sql).into_boxed::<$dialect>();
                        for id in 1..=32 {
                            query = query.bind::<Integer, _>(id);
                        }
                        query.execute(tx).await?;
                    }
                    Ok::<_, Error>(())
                })
                .await
                .unwrap();
                if i >= 5 {
                    results[side].push(start.elapsed());
                }
                assert_eq!(
                    bench_rows::table
                        .count()
                        .get_result::<i64>(&mut $conn)
                        .await
                        .unwrap(),
                    32
                );
            }
        }
        for (case, samples) in ["tx_32_single", "tx_32_batch"].into_iter().zip(results) {
            let elapsed = samples.iter().sum();
            report($backend, case, samples, elapsed);
        }
    }};
}

macro_rules! benchmark {
    ($backend:expr, $connection:ty, $dialect:ty, $url:expr, $parameter:expr) => {{
        let url: &str = $url;
        let mut conn = <$connection>::establish(url).await.unwrap();
        compare!(
            $backend,
            1000,
            "upstream",
            {
                let q = diesel::select(1_i32.into_sql::<Integer>());
                assert_eq!(
                    da::RunQueryDsl::get_result::<i32>(q, &mut conn)
                        .await
                        .unwrap(),
                    1
                );
            },
            "horme",
            {
                select_one!(&mut conn);
            }
        );
        compare!(
            $backend,
            200,
            "upstream_tx",
            {
                conn.transaction(async |tx| {
                    let q = diesel::select(1_i32.into_sql::<Integer>());
                    assert_eq!(da::RunQueryDsl::get_result::<i32>(q, tx).await.unwrap(), 1);
                    Ok::<_, Error>(())
                })
                .await
                .unwrap();
            },
            "horme_tx",
            {
                horme::transaction(&mut conn, async |tx| {
                    select_one!(tx);
                    Ok::<_, Error>(())
                })
                .await
                .unwrap();
            }
        );
        sql_query("CREATE TEMPORARY TABLE bench_rows(id INTEGER PRIMARY KEY)")
            .execute(&mut conn)
            .await
            .unwrap();
        for start in (1..=10000).step_by(250) {
            let values = (start..start + 250)
                .map(|id| format!("({id})"))
                .collect::<Vec<_>>()
                .join(",");
            sql_query(format!("INSERT INTO bench_rows VALUES {values}"))
                .execute(&mut conn)
                .await
                .unwrap();
        }
        for n in [1, 1000, 10000] {
            let rows = || {
                bench_rows::table
                    .filter(bench_rows::id.le(n))
                    .order(bench_rows::id)
                    .select(bench_rows::id)
            };
            // Keep the unbounded reader's pending network rows out of the
            // next LIMIT 1 sample. Warm up each series separately.
            for method in ["first", "get_result", "load"] {
                let mut samples = Vec::with_capacity(100);
                for i in 0..110 {
                    let start = Instant::now();
                    match method {
                        "first" => assert_eq!(rows().first::<i32>(&mut conn).await.unwrap(), 1),
                        "get_result" => {
                            assert_eq!(rows().get_result::<i32>(&mut conn).await.unwrap(), 1)
                        }
                        _ => assert_eq!(
                            rows().load::<i32>(&mut conn).await.unwrap().len(),
                            n as usize
                        ),
                    }
                    if i >= 10 {
                        samples.push(start.elapsed());
                    }
                }
                let elapsed = samples.iter().sum();
                report($backend, &format!("{method}_{n}"), samples, elapsed);
            }
        }
        writes!($backend, conn, $dialect, $parameter);
        pool_cases!($backend, $connection, url);
    }};
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    println!("backend,case,n,p50_us,p95_us,p99_us,p999_us,max_us,ops_s");
    benchmark!(
        "sqlite",
        da::sync_connection_wrapper::SyncConnectionWrapper<diesel::SqliteConnection>,
        diesel::sqlite::Sqlite,
        ":memory:",
        |_| "(?)".to_owned()
    );
    #[cfg(feature = "postgres")]
    if let Ok(url) = std::env::var("HORME_PG_URL") {
        benchmark!(
            "postgres",
            da::AsyncPgConnection,
            diesel::pg::Pg,
            &url,
            |i| format!("(${i})")
        );
    }
    #[cfg(feature = "mysql")]
    if let Ok(url) = std::env::var("HORME_MYSQL_URL") {
        benchmark!(
            "mysql",
            da::AsyncMysqlConnection,
            diesel::mysql::Mysql,
            &url,
            |_| "(?)".to_owned()
        );
    }
}
