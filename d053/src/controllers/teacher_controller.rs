use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool, get_dbconn},
    dtos::{
        search_item::{self, SearchItem},
        teacher_dtos::{GetTeacherResponse, GetTeacherResponseSample, PostTeacher},
    },
    error::app_error::AppError,
    services::teacher_service::{
        create_teacher_service, get_teacher_by_id_service, list_teacher_service,
    },
    utils::pagination::Pagination,
};

pub async fn create_teacher_controller(
    State(pool): State<DbPool>,
    Json(data): Json<PostTeacher>,
) -> Result<(StatusCode, Json<GetTeacherResponseSample>), (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = create_teacher_service(data, &mut conn);

    match res {
        Ok(v) => Ok((StatusCode::OK, Json(v))),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn get_teacher_by_id_controller(
    State(pool): State<DbPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<GetTeacherResponse>, (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = get_teacher_by_id_service(id, &mut conn);

    match res {
        Ok(v) => Ok(Json(v)),
        Err(e) => Err(e.to_tuple()),
    }
}

pub async fn list_teachers_controller(
    State(pool): State<DbPool>,
    Query(search_item): Query<SearchItem>,
) -> Result<Json<Pagination<GetTeacherResponse>>, (StatusCode, Json<AppError>)> {
    let mut conn: DbConn = get_dbconn(pool)?;

    let res = list_teacher_service(search_item.get_term(), search_item.get_page(), &mut conn);

    match res {
        Ok(v) => Ok(Json(v)),
        Err(e) => Err(e.to_tuple()),
    }
}
