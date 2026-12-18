use diesel::{
    OptionalExtension, QueryDsl, RunQueryDsl, SelectableHelper, TextExpressionMethods,
    associations::HasTable,
};
use uuid::Uuid;

use crate::models::aluno::{Aluno, AlunoPayload, AlunoWithUser};
use crate::utils::coringate::coringate;
use crate::{
    db::DbConn,
    error::app_error::AppError,
    models::users::{Users, UsersPayload},
    repositories::user_repository::post_user,
    schema::{aluno, aluno::dsl::*, aluno::table, users},
    utils::pagination::{Pagination, PaginationProps},
};

pub fn post_aluno(
    aluno_data: AlunoPayload,
    user_payload: UsersPayload,
    conn: &mut DbConn,
) -> Result<Aluno, AppError> {
    let user = post_user(user_payload, conn)?;

    let aluno_data_with_user_id = Aluno {
        classmate_id: user.id,
        turm_name: aluno_data.turm_name,
    };

    diesel::insert_into(aluno::table)
        .values(&aluno_data_with_user_id)
        .returning(Aluno::as_returning())
        .get_result(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}

pub fn get_aluno_by_id(aluno_id: Uuid, conn: &mut DbConn) -> Result<AlunoWithUser, AppError> {
    let res = aluno::table
        .find(aluno_id)
        .inner_join(users::table)
        .select((Aluno::as_select(), Users::as_select()))
        .first::<(Aluno, Users)>(conn)
        .optional()
        .map_err(|e| AppError::new_internal_server_error(Some(e)))?;

    match res {
        Some((aluno_data, user)) => Ok(AlunoWithUser {
            aluno: aluno_data,
            user,
        }),
        None => Err(AppError::new_not_found_error()),
    }
}

pub fn list_alunos(
    page: i64,
    search: &String,
    conn: &mut DbConn,
) -> Result<Pagination<AlunoWithUser>, AppError> {
    let pagination = PaginationProps::new(Some(page));

    let query = || {
        aluno::table
            .inner_join(users::table)
            .filter(users::name_user.like(coringate(search)))
            .into_boxed()
    };

    let count = query()
        .execute(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))? as i64;

    query()
        .select((Aluno::as_select(), Users::as_select()))
        .limit(pagination.page_size)
        .offset(pagination.calculate_offset())
        .load::<(Aluno, Users)>(conn)
        .map(|data| Pagination {
            data: data
                .iter()
                .map(|v| AlunoWithUser {
                    aluno: v.0.clone(),
                    user: v.1.clone(),
                })
                .collect(),
            total_elements: count,
            total_pages: pagination.get_total_pages(count),
            page: pagination.page,
            size_page: pagination.page_size,
        })
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}
