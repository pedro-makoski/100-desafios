use chrono::NaiveDate;
use diesel::{Insertable, Selectable, deserialize::Queryable, dsl::Nullable, sql_types::Date};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{schema::users, utils::past_or_present::is_past_or_present};


#[derive(Deserialize, Insertable, Validate)]
#[diesel(table_name = users)]
pub struct UserPayload {

    #[validate(length(min = 3, max = 250, message = "O nome deve ter entre 3 e 250 caracteres"))]
    pub name_user: String,

    #[validate(email(message = "Formato de email inválido"))]
    pub email: String,

    #[validate(custom(function = "is_past_or_present"))]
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
