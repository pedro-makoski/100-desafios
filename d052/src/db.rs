use diesel::{Connection, pg::PgConnection};

use crate::utils::env::{get_value_and_stop_if_not_exists, load_env};

pub fn create_db_conection() -> PgConnection {
    load_env();

    let db_url = get_value_and_stop_if_not_exists("DATABASE_URL"
        .to_string());

    PgConnection::establish(db_url.as_str())
        .unwrap_or_else(|e| 
                panic!("Falha ao conectar com o banco de dados {}", e))
}