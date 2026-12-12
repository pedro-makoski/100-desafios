use axum::http::StatusCode;
use diesel::{PgConnection, r2d2::{ConnectionManager, PooledConnection}};

use crate::{db::DbPool, models::error::AppError};

pub type DbConn = PooledConnection<ConnectionManager<PgConnection>>;

pub fn get_conection_on_pool(pool: &DbPool) -> Result<DbConn, AppError> {
    pool.get()
        .map_err(|_| AppError::new("Erro ao obter conexão", StatusCode::INTERNAL_SERVER_ERROR))
}