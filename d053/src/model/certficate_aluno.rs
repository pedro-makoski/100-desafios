use diesel::{Selectable, associations::Associations, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;

use crate::{model::aluno::Aluno, schema::certificate_aluno};

#[derive(Insertable, Queryable, Selectable, Debug, Serialize, Associations)]
#[diesel(table_name = certificate_aluno)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[diesel(belongs_to(Aluno, foreign_key = aluno_id))]
pub struct CertificateAluno {
    id: Uuid,
    owner_certificate: Option<String>,
    name_cerficate: Option<String>,
    aluno_id: Option<Uuid>,
}
