use diesel::{Selectable, associations::{Associations, Identifiable}, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    models::{aluno::Aluno, teacher::Teacher},
    schema::classmate_teacher,
};

#[derive(Insertable, Selectable, Queryable, Associations, Debug, Serialize, Identifiable)]
#[diesel(table_name = classmate_teacher)]
#[diesel(primary_key(classmate_id, teacher_id))]
#[diesel(belongs_to(Aluno, foreign_key = classmate_id))]
#[diesel(belongs_to(Teacher, foreign_key = teacher_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ClassmateTeacher {
    pub classmate_id: Uuid,
    pub teacher_id: Uuid,
}
