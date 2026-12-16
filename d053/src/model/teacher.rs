use diesel::{Selectable, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;
use validator::Validate;

use crate::schema::{rust_types::Especialization, teacher};

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Validate)]
#[diesel(table_name = teacher)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Teacher {
    user_id: Uuid,
    area: Option<Especialization>
}