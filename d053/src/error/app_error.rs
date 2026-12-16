use axum::http::StatusCode;
use serde::Serialize;

#[derive(Serialize)]
pub struct AppError {
    pub message: &'static str,

    #[serde(skip)]
    pub status: StatusCode,
}

impl AppError {
    pub fn new_internal_server_error() -> Self {
        AppError {
            message: "Internal Server Error",
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
