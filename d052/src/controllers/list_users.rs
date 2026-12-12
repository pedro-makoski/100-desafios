use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use serde::Deserialize;
use uuid::Uuid;

use crate::{controllers::get_conection_on_pool::get_conection_on_pool, db::DbPool, dtos::user_dtos::GetUserResponse, models::{error::AppError, pagination::PaginatedResponse}, services::user_service::{get_user, get_users_service}};

#[derive(serde::Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
}

pub async fn get_users(
    State(pool): State<DbPool>,
    Query(params): Query<PaginationParams>
) -> Result<(StatusCode, Json<PaginatedResponse<GetUserResponse>>), (StatusCode, Json<AppError>)> {
    let mut conn = get_conection_on_pool(&pool)
        .map_err(|e| (e.status_code, Json(e)))?;

    let res = get_users_service(params.page.unwrap_or(1), &mut conn)
        .map_err(|e| (e.status_code, Json(e)))?;

    Ok((StatusCode::OK, Json(res)))
}