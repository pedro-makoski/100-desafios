use crate::{
    db::DbConn,
    dtos::users_dto::{CreateUpdateUsersDto, GetUserDto},
    error::app_error::AppError,
    repositories::user_repository::{delete_user, get_user_by_id, get_users, post_user, put_user},
    utils::pagination::Pagination,
};
use uuid::Uuid;
use validator::Validate;

pub fn create_user_service(
    data: CreateUpdateUsersDto,
    conn: &mut DbConn,
) -> Result<GetUserDto, AppError> {
    let payload = data.to_payload();

    let validation = payload.validate();

    if let Err(e) = validation {
        return Err(AppError::from_validation_error(e));
    }

    let res = post_user(payload, conn)?;

    Ok(GetUserDto::from(res))
}

pub fn update_user_service(
    id: Uuid,
    data: CreateUpdateUsersDto,
    conn: &mut DbConn,
) -> Result<GetUserDto, AppError> {
    let payload = data.to_payload();

    let validation = payload.validate();

    if let Err(e) = validation {
        return Err(AppError::from_validation_error(e));
    }

    let res = put_user(id, payload, conn)?;

    Ok(GetUserDto::from(res))
}

pub fn delete_user_service(id_user: Uuid, conn: &mut DbConn) -> Result<(), AppError> {
    let user: crate::models::users::Users = get_user_by_id(id_user, conn)?;

    delete_user(id_user, conn)
}

pub fn get_user_by_id_service(id_user: Uuid, conn: &mut DbConn) -> Result<GetUserDto, AppError> {
    let user = get_user_by_id(id_user, conn)?;

    Ok(GetUserDto::from(user))
}

pub fn list_users_service(
    term: String,
    page: i64,
    conn: &mut DbConn,
) -> Result<Pagination<GetUserDto>, AppError> {
    let data = get_users(&term, page, conn)?;

    Ok(data.map(|v| GetUserDto::from(v)))
}
