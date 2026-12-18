use diesel::{
    Selectable,
    associations::{Associations, Identifiable},
    deserialize::Queryable,
    prelude::Insertable,
};
use serde::Serialize;
use uuid::Uuid;
use validator::Validate;

use crate::{
    models::users::{Users, UsersPayload},
    schema::{rust_types::Especialization, teacher},
};

#[derive(
    Queryable, Selectable, Insertable, Debug, Serialize, Associations, Clone, Copy, Identifiable,
)]
#[diesel(table_name = teacher)]
#[diesel(primary_key(user_id))]
#[diesel(belongs_to(Users, foreign_key = user_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Teacher {
    pub user_id: Uuid,
    pub area: Option<Especialization>,
}

#[derive(Insertable)]
#[diesel(table_name = teacher)]
pub struct TeacherPayload {
    pub area: Option<Especialization>,
}

#[derive(Serialize)]
pub struct TeacherWithUser {
    pub teacher: Teacher,
    pub user: Users,
}
