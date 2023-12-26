# `rs-horme-sqlite`

Horme's `Getting Started` guide using SQLite instead of Postgresql

## Usage

```
$ echo "DATABASE_URL=file:test.db" > .env
$ horme migration run

$ cargo run --bin show_posts
```
