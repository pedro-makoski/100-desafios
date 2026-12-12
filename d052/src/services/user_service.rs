use axum::http::StatusCode;
use diesel::{PgConnection};
use uuid::Uuid;
use validator::Validate;

use crate::{dtos::user_dtos::{CreateUpdateUserRequest, GetUserResponse}, models::{error::AppError, pagination::PaginatedResponse, user::UserPayload}, repositories::user_repository::{delete_user_in_db, exists_user_by_email, get_user_by_id, get_users, new_user, update_user}};

fn post_user(data: &CreateUpdateUserRequest, conn: &mut PgConnection) -> Result<GetUserResponse, AppError> {
    match user_validate(data, conn) {
        Ok(v) => match new_user(v, conn) {
            Ok(v) => Ok(GetUserResponse::from(v)),
            Err(e) => Err(e)
        }
        Err(e) => Err(e)
    }
}

fn put_user(userId: Uuid, data: &CreateUpdateUserRequest, conn: &mut PgConnection) -> Result<GetUserResponse, AppError> {
    match user_validate(data, conn) {
        Ok(v) => match update_user(userId, v, conn) {
            Ok(v) => Ok(GetUserResponse::from(v)),
            Err(e) => Err(e)
        }
        Err(e) => Err(e)
    }
}

fn delete_user(userId: Uuid, conn: &mut PgConnection) -> Result<(), AppError>{
    match delete_user_in_db(userId, conn) {
        Some(v) => Err(v),
        None => Ok(())
    }
}

fn get_user(user_id: Uuid, conn: &mut PgConnection) -> Result<GetUserResponse, AppError> {
    match get_user_by_id(user_id, conn) {
        Ok(v) => Ok(GetUserResponse::from(v)),
        Err(e) => Err(e)
    }
}

fn get_users_service(page: i64, conn: &mut PgConnection) -> 
    Result<PaginatedResponse<GetUserResponse>, AppError> {
    match get_users(page, conn) {
        Ok(r) => {
            Ok(PaginatedResponse::<GetUserResponse> {
                data: r.data.into_iter().map(GetUserResponse::from).collect(),
                page: r.page,
                per_page: r.per_page,
                total_items: r.total_items,
                total_pages: r.total_pages
            })
        },
        Err(e) => Err(e)
    }
}

fn user_validate(data: &CreateUpdateUserRequest, conn: &mut PgConnection) -> Result<UserPayload, AppError> {
    let email_exists = exists_user_by_email(&data.email, conn);

    if email_exists {
        return Err(AppError::new("Esse email já está sendo usado", 
            StatusCode::BAD_REQUEST));
    }

    let user = data.to_user_payload();

    if let Err(e) = user.validate() {
        let detalhes: Vec<String> = e
            .field_errors()
            .iter()
            .flat_map(|(campo, erros)| {
                erros.iter().map(move |erro| {
                    let msg = erro.message.as_deref()
                        .unwrap_or(erro.code.as_ref());
                    format!("{}: {}", campo, msg)
                })
            })
            .collect();

        return Err(AppError::new_with_string(
            format!("Usuário inválido: {}", detalhes.join(" | ")), 
            StatusCode::BAD_REQUEST));
    }

    Ok(user)
}

