use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool, get_dbconn},
    dtos::{
        search_item::SearchItem,
        users_dto::{CreateUpdateUsersDto, GetUserDto},
    },
    error::app_error::AppError,
    repositories::user_repository::{delete_user, get_user_by_id},
    services::user_service::{
        create_user_service, delete_user_service, get_user_by_id_service, list_users_service,
        update_user_service,
    },
    utils::pagination::{Pagination, PaginationProps},
};

pub async fn create_user_controller(
    State(pool): State<DbPool>,
    Json(data): Json<CreateUpdateUsersDto>,
) -> Result<(StatusCode, Json<GetUserDto>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = create_user_service(data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::CREATED, Json(v))),
        Err(e) => Err((e.status, Json(e))),
    }
}

pub async fn update_user_controller(
    State(pool): State<DbPool>,
    Json(data): Json<CreateUpdateUsersDto>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<GetUserDto>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = update_user_service(id, data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn put_user_controller(
    State(pool): State<DbPool>,
    Json(data): Json<CreateUpdateUsersDto>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<GetUserDto>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = update_user_service(id, data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn delete_user_controller(
    State(pool): State<DbPool>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = delete_user_service(id, &mut conn);

    match res {
        Ok(_) => Ok(StatusCode::OK),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn get_user_by_id_controller(
    State(pool): State<DbPool>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<GetUserDto>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = get_user_by_id_service(id, &mut conn);

    match res {
        Ok(r) => Ok((StatusCode::OK, Json(r))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn list_users_controller(
    State(pool): State<DbPool>,
    Query(params): Query<SearchItem>,
) -> Result<Json<Pagination<GetUserDto>>, (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = list_users_service(params.term, params.page, &mut conn);

    match res {
        Ok(r) => Ok(Json(r)),
        Err(e) => Err(e.to_tuple()),
    }
}
