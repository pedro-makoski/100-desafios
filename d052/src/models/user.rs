use chrono::NaiveDate;
use diesel::{Insertable, Selectable, deserialize::Queryable, dsl::Nullable, sql_types::Date};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::schema::users;

#[derive(Deserialize, Insertable)]
#[diesel(table_name = users)]
pub struct UserPayload {
    pub name_user: String,
    pub email: String,
    pub born_date: NaiveDate,
}

#[derive(Queryable, Selectable, Debug, Serialize)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: Uuid,
    pub name_user: String,
    pub email: String,
    pub born_date: Option<NaiveDate>,
}
