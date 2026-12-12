use axum::{Json, extract::{Path, State}, http::StatusCode};
use uuid::Uuid;

use crate::{controllers::get_conection_on_pool::get_conection_on_pool, db::DbPool, dtos::user_dtos::GetUserResponse, models::error::AppError, services::user_service::get_user};

pub async fn get_user_by_id(
    State(pool): State<DbPool>,
    Path(user_id): Path<Uuid>
) -> Result<(StatusCode, Json<GetUserResponse>), (StatusCode, Json<AppError>)> {
    let mut conn = get_conection_on_pool(&pool)
        .map_err(|e| (e.status_code, Json(e)))?;

    let res = get_user(user_id, &mut conn)
        .map_err(|e| (e.status_code, Json(e)))?;

    Ok((StatusCode::OK, Json(res)))
}