use axum::{Json, extract::State, http::StatusCode};

use crate::{controllers::get_conection_on_pool::get_conection_on_pool, db::DbPool, dtos::user_dtos::{CreateUpdateUserRequest, GetUserResponse}, models::error::AppError, services::user_service::post_user};

pub fn create_user_controller(
    Json(payload): Json<CreateUpdateUserRequest>,
    State(pool): State<DbPool>,
) -> Result<(StatusCode, Json<GetUserResponse>), (StatusCode, Json<AppError>)> {
    let mut conn = get_conection_on_pool(&pool)
        .map_err(|e| (e.status_code, Json(e)))?;

    let user = post_user(&payload, &mut conn)
        .map_err(|e| (e.status_code, Json(e)))?;

    Ok((StatusCode::CREATED, Json(user)))
}