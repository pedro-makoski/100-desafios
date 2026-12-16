use diesel::{RunQueryDsl, SelectableHelper, query_dsl::methods::FindDsl};
use uuid::Uuid;

use crate::{
    db::{DbConn, DbPool}, 
    error::app_error::AppError, 
    model::users::{
        Users, UsersPayload
    }, 
    schema::users::{self, dsl::*}};

pub fn post_user(user: UsersPayload, conn: &mut DbConn) -> Result<Users, AppError> {
    diesel::insert_into(users::table)
        .values(&user)
        .returning(Users::as_returning())
        .get_result(conn)
        .map_err(| _ | AppError::new_internal_server_error())
}

pub fn put_user(id_user: Uuid, user: UsersPayload, conn: &mut DbConn) -> Result<Users, AppError> {
    diesel::update(users.find(id_user))
        .set(&user)
        .returning(Users::as_returning())
        .get_result(conn)
        .map_err(| _ | AppError::new_internal_server_error())
}