use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::certficate_aluno::{CertificateAluno, CertificateAlunoPayload};

#[derive(Deserialize)]
pub struct CertificateAlunoRequest {
    pub owner_certificate: Option<String>,
    pub name_cerficate: Option<String>,
    pub aluno_id: Uuid,
}

impl CertificateAlunoRequest {
    pub fn to_payload(&self) -> CertificateAlunoPayload {
        CertificateAlunoPayload {
            owner_certificate: self.owner_certificate.clone(),
            name_cerficate: self.name_cerficate.clone(),
            aluno_id: Some(self.aluno_id),
        }
    }
}

#[derive(Serialize)]
pub struct CertificateAlunoResponse {
    pub certificate_id: Uuid,
    pub owner_certificate: Option<String>,
    pub name_cerficate: Option<String>,
    pub aluno_id: Option<Uuid>,
}

impl CertificateAlunoResponse {
    pub fn from(value: &CertificateAluno) -> Self {
        CertificateAlunoResponse {
            certificate_id: value.id,
            owner_certificate: value.owner_certificate.clone(),
            name_cerficate: value.name_cerficate.clone(),
            aluno_id: value.aluno_id,
        }
    }
}
