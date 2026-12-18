use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool, get_dbconn},
    dtos::{
        alunos_dto::GetAlunoResponse, classmate_teacher_dto::ClassmateTeacherDto,
        teacher_dtos::GetTeacherResponse,
    },
    error::app_error::AppError,
    services::classmate_teacher_service::{
        create_classmate_teacher_service, get_classmates_of_teacher_service,
    },
};

pub async fn create_classmate_teacher_controller(
    State(pool): State<DbPool>,
    Json(data): Json<ClassmateTeacherDto>,
) -> Result<(StatusCode, Json<ClassmateTeacherDto>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = create_classmate_teacher_service(data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn get_classmates_of_teacher_controller(
    State(pool): State<DbPool>,
    Path(teacher_id): Path<Uuid>,
) -> Result<(StatusCode, Json<Vec<GetAlunoResponse>>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = get_classmates_of_teacher_service(teacher_id, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}
