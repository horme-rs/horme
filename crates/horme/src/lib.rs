#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod batch;
mod connection;
mod error;
mod run_query_dsl;
mod scope;
mod transaction;

pub use batch::InsertMany;
pub use connection::{Db, GetConnection};
/// The upstream Diesel query builder, types, and derive macros.
pub use diesel;
/// The upstream async connections and explicit streaming API.
pub use diesel_async;
pub use error::{Error, OptionalExtension, Result};
pub use run_query_dsl::{RunQueryDsl, SaveChangesDsl, execute};
pub use transaction::{TransactionCallback, transaction};

/// Upstream connection pool builders and manager types.
pub mod pool {
    #[cfg(feature = "bb8")]
    pub use diesel_async::pooled_connection::bb8;
    #[cfg(feature = "deadpool")]
    pub use diesel_async::pooled_connection::deadpool;
    #[cfg(any(feature = "deadpool", feature = "bb8"))]
    pub use diesel_async::pooled_connection::{
        AsyncDieselConnectionManager, ManagerConfig, RecyclingMethod,
    };
}

/// Diesel's query-building traits with Horme's async execution traits.
///
/// Prefer this prelude to importing multiple `RunQueryDsl` traits together.
pub mod prelude {
    pub use diesel::prelude::*;
    pub use diesel_async::AsyncConnection;

    pub use crate::{
        Db, Error, GetConnection, OptionalExtension, Result, RunQueryDsl, SaveChangesDsl,
    };
}
