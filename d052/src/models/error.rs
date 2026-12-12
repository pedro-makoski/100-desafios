use axum::http::StatusCode;
use serde::Serialize;

#[derive(Serialize)]
pub struct AppError {
    pub status_code: u16,
    pub message: String,
}

impl AppError {
    pub fn new(message: &'static str, status_code: StatusCode) -> Self {
        return AppError {
            status_code: status_code.as_u16(),
            message: message.to_string(),
        };
    }

    pub fn new_with_string(message: String, status_code: StatusCode) -> Self {
        return AppError {
            status_code: status_code.as_u16(),
            message: message,
        };
    }
}
