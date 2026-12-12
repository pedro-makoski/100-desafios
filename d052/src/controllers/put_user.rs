use axum::{Json, extract::{Path, State}, http::StatusCode};
use uuid::Uuid;

use crate::{controllers::get_conection_on_pool::get_conection_on_pool, db::DbPool, dtos::user_dtos::{CreateUpdateUserRequest, GetUserResponse}, models::error::AppError, services::user_service::put_user};

pub async fn put_user_controller(
    State(pool): State<DbPool>,
    Path(user_id): Path<Uuid>,
    Json(payload): Json<CreateUpdateUserRequest>
) -> Result<(StatusCode, Json<GetUserResponse>), (StatusCode, Json<AppError>)> {
    let mut conn = get_conection_on_pool(&pool)
        .map_err(|e| (e.status_code, Json(e)))?;

    let user = put_user(user_id, &payload, &mut conn)
        .map_err(|e| (e.status_code, Json(e)))?;

    Ok((StatusCode::OK, Json(user)))
}