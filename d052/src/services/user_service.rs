use axum::http::StatusCode;
use uuid::Uuid;
use validator::Validate;

use crate::{controllers::get_conection_on_pool::DbConn, dtos::user_dtos::{CreateUpdateUserRequest, GetUserResponse}, models::{error::AppError, pagination::PaginatedResponse, user::UserPayload}, repositories::user_repository::{delete_user_in_db, exists_user_by_email, get_user_by_id, get_users, new_user, update_user}};

pub fn post_user(data: &CreateUpdateUserRequest, conn: &mut DbConn) -> Result<GetUserResponse, AppError> {
    match user_validate(data, conn) {
        Ok(v) => match new_user(v, conn) {
            Ok(v) => Ok(GetUserResponse::from(v)),
            Err(e) => Err(e)
        }
        Err(e) => Err(e)
    }
}

pub fn put_user(user_id: Uuid, data: &CreateUpdateUserRequest, conn: &mut DbConn) -> Result<GetUserResponse, AppError> {
    match user_validate(data, conn) {
        Ok(v) => match update_user(user_id, v, conn) {
            Ok(v) => Ok(GetUserResponse::from(v)),
            Err(e) => Err(e)
        }
        Err(e) => Err(e)
    }
}

pub fn delete_user(user_id: Uuid, conn: &mut DbConn) -> Result<(), AppError>{
    match delete_user_in_db(user_id, conn) {
        Some(v) => Err(v),
        None => Ok(())
    }
}

pub fn get_user(user_id: Uuid, conn: &mut DbConn) -> Result<GetUserResponse, AppError> {
    match get_user_by_id(user_id, conn) {
        Ok(v) => Ok(GetUserResponse::from(v)),
        Err(e) => Err(e)
    }
}

pub fn get_users_service(page: i64, conn: &mut DbConn) -> 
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

fn user_validate(data: &CreateUpdateUserRequest, conn: &mut DbConn) -> Result<UserPayload, AppError> {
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

