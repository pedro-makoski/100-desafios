use axum::{Json, extract::{Path, State}, http::StatusCode};
use uuid::Uuid;

use crate::{controllers::get_conection_on_pool::get_conection_on_pool, db::DbPool, dtos::user_dtos::{CreateUpdateUserRequest, GetUserResponse}, models::error::AppError, services::user_service::{delete_user, put_user}};

pub async fn delete_user_controller(
    State(pool): State<DbPool>,
    Path(user_id): Path<Uuid>
) -> Result<(StatusCode), (StatusCode, Json<AppError>)> {
    let mut conn = get_conection_on_pool(&pool)
        .map_err(|e| (e.status_code, Json(e)))?;

    delete_user(user_id, &mut conn)
        .map_err(|e| (e.status_code, Json(e)))?;

    Ok((StatusCode::NO_CONTENT))
}