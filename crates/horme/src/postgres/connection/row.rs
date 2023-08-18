use super::result::PostgresResult;
use crate::backend::Backend;
use crate::postgres::value::TypeOidLookup;
use crate::postgres::{Postgres, PostgresValue};
use crate::row::*;
use std::rc::Rc;

#[derive(Clone)]
#[allow(missing_debug_implementations)]
pub struct PostgresRow {
    db_result: Rc<PostgresResult>,
    row_idx: usize,
}

impl PostgresRow {
    pub(crate) fn new(db_result: Rc<PostgresResult>, row_idx: usize) -> Self {
        PostgresRow { db_result, row_idx }
    }
}

impl RowSealed for PostgresRow {}

impl<'a> Row<'a, Postgres> for PostgresRow {
    type Field<'f> = PostgresField<'f> where 'a: 'f, Self: 'f;
    type InnerPartialRow = Self;

    fn field_count(&self) -> usize {
        self.db_result.column_count()
    }

    fn get<'b, I>(&'b self, idx: I) -> Option<Self::Field<'b>>
    where
        'a: 'b,
        Self: RowIndex<I>,
    {
        let idx = self.idx(idx)?;
        Some(PostgresField {
            db_result: &self.db_result,
            row_idx: self.row_idx,
            col_idx: idx,
        })
    }

    fn partial_row(&self, range: std::ops::Range<usize>) -> PartialRow<'_, Self::InnerPartialRow> {
        PartialRow::new(self, range)
    }
}

impl RowIndex<usize> for PostgresRow {
    fn idx(&self, idx: usize) -> Option<usize> {
        if idx < self.field_count() {
            Some(idx)
        } else {
            None
        }
    }
}

impl<'a> RowIndex<&'a str> for PostgresRow {
    fn idx(&self, field_name: &'a str) -> Option<usize> {
        (0..self.field_count()).find(|idx| self.db_result.column_name(*idx) == Some(field_name))
    }
}

#[allow(missing_debug_implementations)]
pub struct PostgresField<'a> {
    db_result: &'a PostgresResult,
    row_idx: usize,
    col_idx: usize,
}

impl<'a> Field<'a, Postgres> for PostgresField<'a> {
    fn field_name(&self) -> Option<&str> {
        self.db_result.column_name(self.col_idx)
    }

    fn value(&self) -> Option<<Postgres as Backend>::RawValue<'_>> {
        let raw = self.db_result.get(self.row_idx, self.col_idx)?;

        Some(PostgresValue::new_internal(raw, self))
    }
}

impl<'a> TypeOidLookup for PostgresField<'a> {
    fn lookup(&self) -> std::num::NonZeroU32 {
        self.db_result.column_type(self.col_idx)
    }
}
