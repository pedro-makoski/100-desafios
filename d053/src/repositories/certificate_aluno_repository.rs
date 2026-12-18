use diesel::{Insertable, RunQueryDsl, SelectableHelper, prelude::*};
use uuid::Uuid;

use crate::{
    db::DbConn,
    error::app_error::AppError,
    models::certficate_aluno::{CertificateAluno, CertificateAlunoPayload},
    repositories::{aluno_repository::get_aluno_by_id, user_repository::get_user_by_id},
    schema::{aluno::table, certificate_aluno},
};

pub fn create_certificate(
    certificate_payload: CertificateAlunoPayload,
    conn: &mut DbConn,
) -> Result<CertificateAluno, AppError> {
    let id_aluno = certificate_payload
        .aluno_id
        .ok_or_else(AppError::new_not_found_error)?;

    let user = get_user_by_id(id_aluno, conn)?;

    diesel::insert_into(certificate_aluno::table)
        .values(&certificate_payload)
        .returning(CertificateAluno::as_returning())
        .get_result(conn)
        .map_err(|_| AppError::new_not_found_error())
}

pub fn list_aluno_certificates(
    aluno_id: Uuid,
    conn: &mut DbConn,
) -> Result<Vec<CertificateAluno>, AppError> {
    let aluno = get_aluno_by_id(aluno_id, conn)?;

    CertificateAluno::belonging_to(&aluno.aluno)
        .select(CertificateAluno::as_select())
        .load::<CertificateAluno>(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}
