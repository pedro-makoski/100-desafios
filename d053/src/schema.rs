// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "especialization"))]
    #[diesel(enum_type)]
    pub struct Especialization;
}

pub mod rust_types {
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Copy, Debug, Eq, PartialEq, diesel::types::Enum, Serialize, Deserialize)]
    #[diesel(sql_type = super::sql_types::Especialization)]
    #[serde(rename_all = "snake_case")]
    pub enum Especialization {
        #[diesel(rename = "nature_sciences")]
        NatureSciences,
        #[diesel(rename = "language_sciences")]
        LanguageSciences,
        #[diesel(rename = "humans_sciences")]
        HumansSciences,
        #[diesel(rename = "maths_sciences")]
        MathsSciences,
    }
}

diesel::table! {
    aluno (classmate_id) {
        classmate_id -> Uuid,
        #[max_length = 250]
        turm_name -> Nullable<Varchar>,
    }
}

diesel::table! {
    certificate_aluno (id) {
        id -> Uuid,
        #[max_length = 250]
        owner_certificate -> Nullable<Varchar>,
        #[max_length = 250]
        name_cerficate -> Nullable<Varchar>,
        aluno_id -> Nullable<Uuid>,
    }
}

diesel::table! {
    classmate_teacher (classmate_id, teacher_id) {
        classmate_id -> Uuid,
        teacher_id -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Especialization;

    teacher (user_id) {
        user_id -> Uuid,
        area -> Nullable<Especialization>,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        #[max_length = 250]
        name_user -> Varchar,
        born_date -> Nullable<Date>,
    }
}

diesel::joinable!(aluno -> users (classmate_id));
diesel::joinable!(certificate_aluno -> aluno (aluno_id));
diesel::joinable!(classmate_teacher -> aluno (classmate_id));
diesel::joinable!(classmate_teacher -> teacher (teacher_id));
diesel::joinable!(teacher -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    aluno,
    certificate_aluno,
    classmate_teacher,
    teacher,
    users,
);
