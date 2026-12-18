use diesel::{
    Selectable,
    associations::{Associations, Identifiable},
    deserialize::Queryable,
    prelude::Insertable,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{models::aluno::Aluno, schema::certificate_aluno};

#[derive(Insertable, Queryable, Selectable, Debug, Serialize, Associations, Identifiable)]
#[diesel(table_name = certificate_aluno)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[diesel(belongs_to(Aluno, foreign_key = aluno_id))]
pub struct CertificateAluno {
    pub id: Uuid,
    pub owner_certificate: Option<String>,
    pub name_cerficate: Option<String>,
    pub aluno_id: Option<Uuid>,
}

#[derive(Insertable)]
#[diesel(table_name = certificate_aluno)]
pub struct CertificateAlunoPayload {
    pub owner_certificate: Option<String>,
    pub name_cerficate: Option<String>,
    pub aluno_id: Option<Uuid>,
}
