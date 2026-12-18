use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::classmate_teacher::ClassmateTeacher;

#[derive(Deserialize, Serialize)]
pub struct ClassmateTeacherDto {
    pub classmate_id: Uuid,
    pub teacher_id: Uuid,
}

impl ClassmateTeacherDto {
    pub fn from(value: &ClassmateTeacher) -> Self {
        ClassmateTeacherDto {
            classmate_id: value.classmate_id,
            teacher_id: value.teacher_id,
        }
    }

    pub fn to_payload(&self) -> ClassmateTeacher {
        ClassmateTeacher {
            classmate_id: self.classmate_id,
            teacher_id: self.teacher_id,
        }
    }
}
