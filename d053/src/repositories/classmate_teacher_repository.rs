use diesel::{QueryDsl, RunQueryDsl, SelectableHelper, associations::HasTable, prelude::*};
use uuid::Uuid;

use crate::{
    db::DbConn,
    error::app_error::AppError,
    models::{
        aluno::{Aluno, AlunoWithUser},
        classmate_teacher::ClassmateTeacher,
        teacher::{Teacher, TeacherWithUser},
        users::Users,
    },
    repositories::{aluno_repository::get_aluno_by_id, teacher_repository::get_teacher_by_id},
    schema::{aluno, classmate_teacher, teacher, users},
};

pub fn post_classmate_teacher(
    data: ClassmateTeacher,
    conn: &mut DbConn,
) -> Result<ClassmateTeacher, AppError> {
    get_teacher_by_id(data.teacher_id, conn)?;
    get_aluno_by_id(data.classmate_id, conn)?;

    diesel::insert_into(classmate_teacher::table)
        .values(&data)
        .returning(ClassmateTeacher::as_select())
        .get_result(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}

pub fn get_classmates_of_teacher(
    teacher_id: Uuid,
    conn: &mut DbConn,
) -> Result<Vec<AlunoWithUser>, AppError> {
    let teacher = get_teacher_by_id(teacher_id, conn)?;

    ClassmateTeacher::belonging_to(&teacher.teacher)
        .inner_join(aluno::table)
        .inner_join(users::table.on(users::id.eq(aluno::classmate_id)))
        .select((Aluno::as_select(), Users::as_select()))
        .load::<(Aluno, Users)>(conn)
        .map(|v| {
            v.into_iter()
                .map(|(aluno, user)| AlunoWithUser { aluno, user })
                .collect()
        })
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}
