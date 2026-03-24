use crate::connection::statement_cache::QueryFragmentForCachedStatement;
use crate::pg::Pg;
use crate::result::QueryResult;

#[allow(dead_code)]
pub(super) struct QueryFragmentHelper {
    pub(super) sql: String,
    pub(super) safe_to_cache: bool,
}

impl QueryFragmentForCachedStatement<Pg> for QueryFragmentHelper {
    fn construct_sql(&self, _backend: &Pg) -> QueryResult<String> {
        Ok(self.sql.clone())
    }

    fn is_safe_to_cache_prepared(&self, _backend: &Pg) -> QueryResult<bool> {
        Ok(self.safe_to_cache)
    }
}
