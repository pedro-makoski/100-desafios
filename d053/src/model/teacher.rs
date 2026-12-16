use diesel::{Selectable, associations::Associations, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;
use validator::Validate;

use crate::{
    model::users::Users,
    schema::{rust_types::Especialization, teacher},
};

#[derive(Queryable, Selectable, Insertable, Debug, Serialize, Associations)]
#[diesel(table_name = teacher)]
#[diesel(belongs_to(Users, foreign_key = user_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Teacher {
    user_id: Uuid,
    area: Option<Especialization>,
}
