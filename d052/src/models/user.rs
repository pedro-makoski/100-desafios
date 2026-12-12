use chrono::NaiveDate;
use diesel::{Selectable, deserialize::Queryable, dsl::Nullable, sql_types::Date};
use serde::{Deserialize, Serialize};
use uuid::Uuid;


use crate::schema::users;

#[derive(Deserialize)]
pub struct UserPayload {
    name_user: String,
    email: String,
    born_date: NaiveDate
}

#[derive(Queryable, Selectable, Debug, Serialize)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    id: Uuid,
    name_user: String,
    email: String,
    born_date: Option<NaiveDate>
}