use uuid::Uuid;

use crate::{
    db::DbConn,
    dtos::{
        alunos_dto::GetAlunoResponse, classmate_teacher_dto::ClassmateTeacherDto,
        teacher_dtos::GetTeacherResponse,
    },
    error::app_error::AppError,
    models::teacher::Teacher,
    repositories::{
        aluno_repository::get_aluno_by_id,
        classmate_teacher_repository::{get_classmates_of_teacher, post_classmate_teacher},
        teacher_repository::get_teacher_by_id,
    },
};

pub fn create_classmate_teacher_service(
    data: ClassmateTeacherDto,
    conn: &mut DbConn,
) -> Result<ClassmateTeacherDto, AppError> {
    get_aluno_by_id(data.classmate_id, conn)?;
    get_teacher_by_id(data.teacher_id, conn)?;

    let res = post_classmate_teacher(data.to_payload(), conn)?;

    Ok(ClassmateTeacherDto::from(&res))
}

pub fn get_classmates_of_teacher_service(
    teacher_id: Uuid,
    conn: &mut DbConn,
) -> Result<Vec<GetAlunoResponse>, AppError> {
    get_teacher_by_id(teacher_id, conn)?;

    let res = get_classmates_of_teacher(teacher_id, conn)?;

    Ok(res
        .into_iter()
        .map(|v| GetAlunoResponse::from(&v))
        .collect())
}
