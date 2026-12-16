use diesel::{RunQueryDsl, SelectableHelper};

use crate::{db::{DbConn, DbPool}, error::app_error::AppError, model::users::{Users, UsersPayload}, schema::users};

pub fn post_user(user: UsersPayload, conn: &mut DbConn) -> Result<Users, AppError> {
    diesel::insert_into(users::table)
        .values(&user)
        .returning(Users::as_returning())
        .get_result(conn)
        .map_err(| e | AppError::new_internal_server_error())
}