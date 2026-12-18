use crate::{
    db::{DbConn, DbPool, get_dbconn},
    dtos::{
        alunos_dto::{GetAlunoResponse, GetAlunoResponseSample, PostAluno},
        users_dto::{CreateUpdateUsersDto, GetUserDto},
    },
    error::app_error::AppError,
    models::aluno::AlunoWithUser,
    repositories::{
        aluno_repository::{get_aluno_by_id, list_alunos, post_aluno},
        user_repository::{delete_user, get_user_by_id, get_users, post_user, put_user},
    },
    utils::pagination::Pagination,
};
use uuid::Uuid;
use validator::Validate;

pub fn create_aluno_service(
    data: PostAluno,
    conn: &mut DbConn,
) -> Result<GetAlunoResponseSample, AppError> {
    let (payload_user, payload_aluno) = data.to_user_and_aluno_payload();

    let validation = payload_user.validate();

    if let Err(e) = validation {
        return Err(AppError::from_validation_error(e));
    }

    let res = post_aluno(payload_aluno, payload_user, conn)?;

    Ok(GetAlunoResponseSample::from(&res))
}

pub fn get_aluno_by_id_service(
    aluno_id: Uuid,
    conn: &mut DbConn,
) -> Result<GetAlunoResponse, AppError> {
    let user = get_aluno_by_id(aluno_id, conn)?;

    Ok(GetAlunoResponse::from(&user))
}

pub fn list_alunos_service(
    term: String,
    page: i64,
    conn: &mut DbConn,
) -> Result<Pagination<GetAlunoResponse>, AppError> {
    let data: Pagination<AlunoWithUser> = list_alunos(page, &term, conn)?;

    Ok(data.map(|v| GetAlunoResponse::from(&v)))
}
