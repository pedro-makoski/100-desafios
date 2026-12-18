use uuid::Uuid;

use crate::{
    db::DbConn,
    dtos::certificate_aluno_dtos::{CertificateAlunoRequest, CertificateAlunoResponse},
    error::app_error::AppError,
    models::certficate_aluno,
    repositories::{
        aluno_repository::get_aluno_by_id,
        certificate_aluno_repository::{create_certificate, list_aluno_certificates},
    },
};

pub fn create_certificate_service(
    data: &CertificateAlunoRequest,
    conn: &mut DbConn,
) -> Result<CertificateAlunoResponse, AppError> {
    let aluno = get_aluno_by_id(data.aluno_id, conn)?;

    let res = create_certificate(data.to_payload(), conn)?;

    Ok(CertificateAlunoResponse::from(&res))
}

pub fn list_aluno_certificates_service(
    id_aluno: Uuid,
    conn: &mut DbConn,
) -> Result<Vec<CertificateAlunoResponse>, AppError> {
    get_aluno_by_id(id_aluno, conn)?;

    let res = list_aluno_certificates(id_aluno, conn)?;

    Ok(res
        .into_iter()
        .map(|v| CertificateAlunoResponse::from(&v))
        .collect())
}
