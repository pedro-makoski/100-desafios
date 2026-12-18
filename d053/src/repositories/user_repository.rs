use diesel::{OptionalExtension, QueryDsl, RunQueryDsl, SelectableHelper, TextExpressionMethods};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool},
    error::app_error::AppError,
    models::users::{Users, UsersPayload},
    schema::users::{self, dsl::*},
    utils::{
        coringate::coringate,
        pagination::{Pagination, PaginationProps},
    },
};

pub fn post_user(user: UsersPayload, conn: &mut DbConn) -> Result<Users, AppError> {
    diesel::insert_into(users::table)
        .values(&user)
        .returning(Users::as_returning())
        .get_result(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}

pub fn put_user(id_user: Uuid, user: UsersPayload, conn: &mut DbConn) -> Result<Users, AppError> {
    diesel::update(users.find(id_user))
        .set(&user)
        .returning(Users::as_returning())
        .get_result(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}

pub fn delete_user(id_user: Uuid, conn: &mut DbConn) -> Result<(), AppError> {
    diesel::delete(users.find(id_user))
        .execute(conn)
        .map(|v| ())
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}

pub fn get_user_by_id(id_user: Uuid, conn: &mut DbConn) -> Result<Users, AppError> {
    let res = users::table
        .find(id_user)
        .select(Users::as_select())
        .first(conn)
        .optional();

    match res {
        Ok(r) => match r {
            Some(v) => Ok(v),
            None => Err(AppError::new_not_found_error()),
        },
        Err(e) => Err(AppError::new_internal_server_error(Some(e))),
    }
}

pub fn get_users(
    name_search: &String,
    page: i64,
    conn: &mut DbConn,
) -> Result<Pagination<Users>, AppError> {
    let pagination = PaginationProps::new(Some(page));

    let count: i64 = match users::table
        .filter(name_user.like(coringate(name_search)))
        .count()
        .get_result(conn)
    {
        Ok(v) => v,
        Err(e) => return Err(AppError::new_internal_server_error(Some(e))),
    };

    users::table
        .filter(name_user.like(coringate(name_search)))
        .select(Users::as_select())
        .limit(pagination.page_size)
        .offset(pagination.calculate_offset())
        .load(conn)
        .map(|v| Pagination::<Users> {
            data: v,
            page: pagination.page,
            size_page: pagination.page_size,
            total_elements: count,
            total_pages: pagination.get_total_pages(count),
        })
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}
