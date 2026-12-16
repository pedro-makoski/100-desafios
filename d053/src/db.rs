use diesel::{
    PgConnection,
    r2d2::{ConnectionManager, Pool},
};

use crate::{utils::env::get_value_and_stop_if_not_exists};

pub type DbPool = Pool<ConnectionManager<PgConnection>>;

pub fn create_db_pool() -> DbPool {
    let db_url = get_value_and_stop_if_not_exists("DATABASE_URL".to_string());

    let manager = ConnectionManager::<PgConnection>::new(db_url);

    Pool::builder()
        .build(manager)
        .expect("Fail to create pool conection with database")
}
