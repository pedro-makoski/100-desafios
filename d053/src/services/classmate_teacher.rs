use crate::{
    db::DbConn,
    dtos::classmate_teacher_dto::ClassmateTeacherDto,
    error::app_error::AppError,
    repositories::{
        aluno_repository::get_aluno_by_id, classmate_teacher_repository::post_classmate_teacher,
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
