#![allow(dead_code)]

use crate::deserialize::FromSqlRow;
use crate::expression::AsExpression;
use crate::sql_types::Json;
#[cfg(any(feature = "backend-postgres", feature = "sqlite"))]
use crate::sql_types::Jsonb;

#[derive(AsExpression, FromSqlRow)]
#[horme(foreign_derive)]
#[horme(sql_type = Json)]
#[cfg_attr(any(feature = "backend-postgres", feature = "sqlite"), horme(sql_type = Jsonb))]
struct SerdeJsonValueProxy(serde_json::Value);
