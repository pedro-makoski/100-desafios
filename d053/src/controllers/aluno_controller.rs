use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool, get_dbconn},
    dtos::{
        alunos_dto::{GetAlunoResponse, GetAlunoResponseSample, PostAluno},
        search_item::{self, SearchItem},
    },
    error::app_error::AppError,
    services::aluno_service::{create_aluno_service, get_aluno_by_id_service, list_alunos_service},
    utils::pagination::Pagination,
};

pub async fn create_aluno_controller(
    State(pool): State<DbPool>,
    Json(data): Json<PostAluno>,
) -> Result<(StatusCode, Json<GetAlunoResponseSample>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = create_aluno_service(data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn get_aluno_by_id_controller(
    State(pool): State<DbPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<GetAlunoResponse>, (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = get_aluno_by_id_service(id, &mut conn);

    match res {
        Ok(v) => Ok(Json(v)),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn list_alunos_controller(
    State(pool): State<DbPool>,
    Query(search_item): Query<SearchItem>,
) -> Result<Json<Pagination<GetAlunoResponse>>, (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = list_alunos_service(search_item.get_term(), search_item.get_page(), &mut conn);

    match res {
        Ok(v) => Ok(Json(v)),
        Err(e) => Err(e.to_tuple()),
    }
}
