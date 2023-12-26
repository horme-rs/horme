#![allow(dead_code)]

use crate::deserialize::FromSqlRow;
use crate::expression::AsExpression;
use crate::sql_types::Json;
#[cfg(feature = "postgres_backend")]
use crate::sql_types::Jsonb;

#[derive(AsExpression, FromSqlRow)]
#[horme(foreign_derive)]
#[horme(sql_type = Json)]
#[cfg_attr(feature = "postgres_backend", horme(sql_type = Jsonb))]
struct SerdeJsonValueProxy(serde_json::Value);
