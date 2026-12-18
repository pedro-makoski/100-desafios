use crate::utils::is_past_or_present::is_past_or_present;
use chrono::NaiveDate;
use diesel::prelude::Insertable;
use diesel::query_builder::AsChangeset;
use diesel::{Selectable, deserialize::Queryable};
use serde::Serialize;
use uuid::Uuid;
use validator::Validate;

use crate::schema::users;

#[derive(Insertable, Validate, AsChangeset)]
#[diesel(table_name = users)]
pub struct UsersPayload {
    #[validate(length(
        min = 3,
        max = 250,
        message = "O nome deve ter entre três e 250 caracteres"
    ))]
    pub name_user: String,

    #[validate(custom(function = "is_past_or_present"))]
    pub born_date: Option<NaiveDate>,
}

#[derive(Queryable, Selectable, Debug, Serialize, Validate, Clone)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Users {
    pub id: Uuid,

    pub name_user: String,

    pub born_date: Option<NaiveDate>,
}
