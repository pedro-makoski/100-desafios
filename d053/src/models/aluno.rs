use diesel::{Selectable, associations::{Associations, Identifiable}, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;

use crate::{models::users::Users, schema::aluno};

#[derive(Debug, Insertable, Queryable, Selectable, Serialize, Associations, Clone, Identifiable)]
#[diesel(table_name = aluno)]
#[diesel(belongs_to(Users, foreign_key = classmate_id))]
#[diesel(primary_key(classmate_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Aluno {
    pub classmate_id: Uuid,
    pub turm_name: Option<String>,
}

pub struct AlunoPayload {
    pub turm_name: Option<String>,
}

pub struct AlunoWithUser {
    pub aluno: Aluno,
    pub user: Users
}