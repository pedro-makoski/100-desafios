use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool, get_dbconn},
    dtos::{
        certificate_aluno_dtos::{CertificateAlunoRequest, CertificateAlunoResponse},
        classmate_teacher_dto::ClassmateTeacherDto,
        teacher_dtos::GetTeacherResponse,
    },
    error::app_error::AppError,
    services::{
        certificate_aluno_service::{create_certificate_service, list_aluno_certificates_service},
        classmate_teacher_service::{
            create_classmate_teacher_service, get_classmates_of_teacher_service,
        },
    },
};

pub async fn create_certificate_aluno_controller(
    State(pool): State<DbPool>,
    Json(data): Json<CertificateAlunoRequest>,
) -> Result<(StatusCode, Json<CertificateAlunoResponse>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = create_certificate_service(&data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn list_aluno_certificates_controller(
    State(pool): State<DbPool>,
    Path(aluno_id): Path<Uuid>,
) -> Result<(StatusCode, Json<Vec<CertificateAlunoResponse>>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = list_aluno_certificates_service(aluno_id, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}
