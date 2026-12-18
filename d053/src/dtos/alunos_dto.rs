use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{
    aluno::{Aluno, AlunoPayload, AlunoWithUser},
    users::UsersPayload,
};

#[derive(Deserialize)]
pub struct PostAluno {
    pub name: String,
    pub born_date: Option<NaiveDate>,
    pub turm_name: Option<String>,
}

impl PostAluno {
    pub fn to_user_and_aluno_payload(&self) -> (UsersPayload, AlunoPayload) {
        (
            UsersPayload {
                born_date: self.born_date,
                name_user: self.name.clone(),
            },
            AlunoPayload {
                turm_name: self.turm_name.clone(),
            },
        )
    }
}

#[derive(Serialize)]
pub struct GetAlunoResponse {
    pub classmate_id: Uuid,
    pub turm_name: Option<String>,
    pub name: String,
    pub born_date: Option<NaiveDate>,
}

impl GetAlunoResponse {
    pub fn from(aluno_with_user: &AlunoWithUser) -> Self {
        GetAlunoResponse {
            classmate_id: aluno_with_user.aluno.classmate_id,
            turm_name: aluno_with_user.aluno.turm_name.clone(),
            name: aluno_with_user.user.name_user.clone(),
            born_date: aluno_with_user.user.born_date,
        }
    }
}

#[derive(Serialize)]
pub struct GetAlunoResponseSample {
    pub classmate_id: Uuid,
    pub turm_name: Option<String>,
}

impl GetAlunoResponseSample {
    pub fn from(aluno: &Aluno) -> Self {
        GetAlunoResponseSample {
            classmate_id: aluno.classmate_id,
            turm_name: aluno.turm_name.clone(),
        }
    }
}
