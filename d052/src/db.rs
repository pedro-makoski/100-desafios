use diesel::{Connection, pg::PgConnection};

use crate::utils::env::{get_value_and_stop_if_not_exists, load_env};
use diesel::r2d2::{ConnectionManager, Pool};

pub type DbPool = Pool<ConnectionManager<PgConnection>>;

pub fn create_db_pool() -> DbPool {
    load_env();

    let db_url = get_value_and_stop_if_not_exists("DATABASE_URL".to_string());

    let manager = ConnectionManager
        ::<PgConnection>::new(db_url);
    
    Pool::builder()
        .build(manager)
        .expect("Falha ao criar o pool de conexões")
} 
