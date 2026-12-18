use crate::{
    db::{DbConn, get_dbconn},
    dtos::teacher_dtos::{GetTeacherResponse, GetTeacherResponseSample, PostTeacher},
    error::app_error::AppError,
    models::teacher::TeacherWithUser,
    repositories::teacher_repository::{get_teacher_by_id, list_teachers, post_teacher},
    utils::pagination::Pagination,
};
use uuid::Uuid;
use validator::Validate;

pub fn create_teacher_service(
    data: PostTeacher,
    conn: &mut DbConn,
) -> Result<GetTeacherResponseSample, AppError> {
    let (payload_user, payload_teacher) = data.to_user_and_teacher_payload();

    let validation = payload_user.validate();

    if let Err(e) = validation {
        return Err(AppError::from_validation_error(e));
    }

    let res = post_teacher(payload_teacher, payload_user, conn)?;

    Ok(GetTeacherResponseSample::from(&res))
}

pub fn get_teacher_by_id_service(
    teacher_id: Uuid,
    conn: &mut DbConn,
) -> Result<GetTeacherResponse, AppError> {
    let teacher = get_teacher_by_id(teacher_id, conn)?;

    Ok(GetTeacherResponse::from(&teacher))
}

pub fn list_teacher_service(
    term: String,
    page: i64,
    conn: &mut DbConn,
) -> Result<Pagination<GetTeacherResponse>, AppError> {
    let data: Pagination<TeacherWithUser> = list_teachers(page, &term, conn)?;

    Ok(data.map(|v| GetTeacherResponse::from(&v)))
}
