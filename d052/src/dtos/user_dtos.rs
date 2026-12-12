use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{models::user::{User, UserPayload}, schema::users::email};


#[derive(Deserialize)]
pub struct CreateUpdateUserRequest {
    pub nome: String,
    pub born_date: NaiveDate,
    pub email: String
}

impl CreateUpdateUserRequest {
    pub fn to_user_payload(&self) -> UserPayload {
        UserPayload { 
            name_user: self.nome.clone(), 
            email: self.email.clone(), 
            born_date: self.born_date.clone() }
    }
}

#[derive(Serialize)]
pub struct GetUserResponse {
    pub id: Uuid,
    pub nome: String,
    pub born_date: Option<NaiveDate>,
    pub email: String
}

impl GetUserResponse {
    pub fn from(user: User) -> Self {
        GetUserResponse {
            id: user.id,
            born_date: user.born_date,
            email: user.email,
            nome: user.name_user
        }
    }
}