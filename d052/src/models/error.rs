use axum::http::StatusCode;
use serde::{Serialize, Serializer};

#[derive(Serialize)]
pub struct AppError {
    #[serde(serialize_with = "serialize_status_code")]
    pub status_code: StatusCode,

    pub message: String,
}

impl AppError {
    pub fn new(message: &'static str, status_code: StatusCode) -> Self {
        return AppError {
            status_code: status_code,
            message: message.to_string(),
        };
    }

    pub fn new_with_string(message: String, status_code: StatusCode) -> Self {
        return AppError {
            status_code: status_code,
            message: message,
        };
    }
}

fn serialize_status_code<S>(status: &StatusCode, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_u16(status.as_u16())
}