use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    models::{
        teacher::{Teacher, TeacherPayload, TeacherWithUser},
        users::UsersPayload,
    },
    schema::rust_types::Especialization,
};

#[derive(Deserialize)]
pub struct PostTeacher {
    pub name: String,
    pub born_date: Option<NaiveDate>,
    pub area: Option<Especialization>,
}

impl PostTeacher {
    pub fn to_user_and_teacher_payload(&self) -> (UsersPayload, TeacherPayload) {
        (
            UsersPayload {
                born_date: self.born_date,
                name_user: self.name.clone(),
            },
            TeacherPayload { area: self.area },
        )
    }
}

#[derive(Serialize)]
pub struct GetTeacherResponse {
    pub teacher_id: Uuid,
    pub area: Option<Especialization>,
    pub name: String,
    pub born_date: Option<NaiveDate>,
}

impl GetTeacherResponse {
    pub fn from(teacher_with_user: &TeacherWithUser) -> Self {
        GetTeacherResponse {
            teacher_id: teacher_with_user.teacher.user_id,
            area: teacher_with_user.teacher.area,
            name: teacher_with_user.user.name_user.clone(),
            born_date: teacher_with_user.user.born_date,
        }
    }
}

#[derive(Serialize)]
pub struct GetTeacherResponseSample {
    pub teacher_id: Uuid,
    pub area: Option<Especialization>,
}

impl GetTeacherResponseSample {
    pub fn from(teacher: &Teacher) -> Self {
        GetTeacherResponseSample {
            teacher_id: teacher.user_id,
            area: teacher.area,
        }
    }
}
