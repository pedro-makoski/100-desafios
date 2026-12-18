use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::users::{Users, UsersPayload};

#[derive(Deserialize)]
pub struct CreateUpdateUsersDto {
    pub name_user: String,

    pub born_date: Option<NaiveDate>,
}

impl CreateUpdateUsersDto {
    pub fn to_payload(&self) -> UsersPayload {
        UsersPayload { name_user: self.name_user.clone(), born_date: self.born_date }
    }
}

#[derive(Serialize)]
pub struct GetUserDto {
    pub id: Uuid,

    pub name_user: String,

    pub born_date: Option<NaiveDate>,
}

impl GetUserDto {
    pub fn from(user: Users) -> Self {
        GetUserDto { id: user.id, name_user: user.name_user, born_date: user.born_date }
    }
}