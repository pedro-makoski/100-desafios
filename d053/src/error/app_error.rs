use std::fmt::format;

use axum::{Json, http::StatusCode};
use diesel::result::Error;
use serde::Serialize;
use validator::ValidationErrors;

#[derive(Serialize)]
pub struct AppError {
    pub message: String,

    #[serde(skip)]
    pub status: StatusCode,
}

impl AppError {
    pub fn new_internal_server_error(e: Option<Error>) -> Self {
        if let Some(v) = e {
            return AppError {
                message: v.to_string(),
                status: StatusCode::INTERNAL_SERVER_ERROR,
            };
        }

        AppError {
            message: "Internal Server Error".to_string(),
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn new_not_found_error() -> Self {
        AppError {
            message: "Não foi encontrado esse recurso".to_string(),
            status: StatusCode::NOT_FOUND,
        }
    }

    pub fn from_validation_error(err: ValidationErrors) -> Self {
        AppError {
            message: AppError::concatenate_error(err),
            status: StatusCode::BAD_REQUEST,
        }
    }

    pub fn to_tuple(&self) -> (StatusCode, Json<AppError>) {
        (
            self.status,
            Json(AppError {
                message: self.message.clone(),
                status: self.status,
            }),
        )
    }

    fn concatenate_error(err: ValidationErrors) -> String {
        let res: Vec<String> = err
            .field_errors()
            .iter()
            .flat_map(|(field, errors)| {
                errors.iter().map(move |erro| {
                    let message = erro.message.as_deref().unwrap_or(erro.code.as_ref());

                    format!("{}: {}", field, message)
                })
            })
            .collect();

        format!("Invalid Data: {}", res.join(" | "))
    }
}
