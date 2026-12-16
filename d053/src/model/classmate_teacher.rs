use diesel::{Selectable, associations::Associations, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    model::{aluno::Aluno, teacher::Teacher},
    schema::classmate_teacher,
};

#[derive(Insertable, Selectable, Queryable, Associations, Debug, Serialize)]
#[diesel(table_name = classmate_teacher)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[diesel(belongs_to(Aluno, foreign_key = classmate_id))]
#[diesel(belongs_to(Teacher, foreign_key = teacher_id))]
pub struct ClassmateTeacher {
    pub classmate_id: Uuid,
    pub teacher_id: Uuid,
}
