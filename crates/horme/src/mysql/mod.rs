//! Provides types and functions related to working with MySQL
//!
//! Much of this module is re-exported from database agnostic locations.
//! However, if you are writing code specifically to extend Horme on
//! MySQL, you may need to work with this module directly.

use futures_util::future::BoxFuture;
use futures_util::stream::{self, BoxStream};
use futures_util::{Future, FutureExt, StreamExt, TryStreamExt};
use mysql_async::prelude::Queryable;
use mysql_async::{Opts, OptsBuilder, Statement};

use crate::connection::statement_cache::{MaybeCached, StatementCacheKey};
use crate::mysql::MysqlQueryBuilder;
use crate::query_builder::{
    bind_collector::RawBytesBindCollector, QueryBuilder, QueryFragment, QueryId,
};
use crate::result::{ConnectionError, ConnectionResult};
use crate::stmt_cache::{PrepareCallback, StatementCache};
use crate::QueryResult;
use crate::{AnsiTransactionManager, Connection, SimpleConnection};

pub(crate) mod backend;
#[cfg(feature = "mysql")]
mod connection;
mod value;

pub(crate) mod query_builder;
mod types;

pub use self::backend::{Mysql, MysqlType};
#[cfg(feature = "mysql")]
pub use self::connection::MysqlConnection;
pub use self::query_builder::MysqlQueryBuilder;
pub use self::value::{MysqlValue, NumericRepresentation};

mod error_helper;
mod row;
mod serialize;

use self::error_helper::ErrorHelper;
use self::row::MysqlRow;
use self::serialize::ToSqlHelper;

/// Data structures for MySQL types which have no corresponding Rust type
///
/// Most of these types are used to implement `ToSql` and `FromSql` for higher
/// level types.
pub mod data_types {
    #[doc(inline)]
    pub use super::types::date_and_time::{MysqlTime, MysqlTimestampType};
}

/// MySQL specific sql types
pub mod sql_types {
    #[doc(inline)]
    pub use super::types::{Datetime, Unsigned};
}

#[inline(always)]
fn update_transaction_manager_status<T>(
    query_result: QueryResult<T>,
    transaction_manager: &mut AnsiTransactionManager,
) -> QueryResult<T> {
    if let Err(crate::result::Error::DatabaseError(
        crate::result::DatabaseErrorKind::SerializationFailure,
        _,
    )) = query_result
    {
        transaction_manager
            .status
            .set_requires_rollback_maybe_up_to_top_level(true)
    }
    query_result
}