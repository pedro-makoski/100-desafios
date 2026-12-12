use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use serde::Deserialize;
use uuid::Uuid;

use crate::{controllers::get_conection_on_pool::get_conection_on_pool, db::DbPool, dtos::user_dtos::GetUserResponse, models::{error::AppError, pagination::PaginatedResponse}, services::user_service::{get_user, get_users_service}};

pub fn get_users(
    State(pool): State<DbPool>,
    Query(page): Query<i64>
) -> Result<(StatusCode, Json<PaginatedResponse<GetUserResponse>>), (StatusCode, Json<AppError>)> {
    let mut conn = get_conection_on_pool(&pool)
        .map_err(|e| (e.status_code, Json(e)))?;

    let res = get_users_service(page, &mut conn)
        .map_err(|e| (e.status_code, Json(e)))?;

    Ok((StatusCode::OK, Json(res)))
}