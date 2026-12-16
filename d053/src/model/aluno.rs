use diesel::{Selectable, associations::Associations, deserialize::Queryable, prelude::Insertable};
use serde::Serialize;
use uuid::Uuid;

use crate::{model::users::Users, schema::aluno};

#[derive(Debug, Insertable, Queryable, Selectable, Serialize, Associations)]
#[diesel(table_name = aluno)]
#[diesel(belongs_to(Users, foreign_key = classmate_id))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Aluno {
    classmate_id: Uuid,
    turm_name: Option<String>,
}
