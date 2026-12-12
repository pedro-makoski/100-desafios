use axum::Router;

use crate::{db::{DbPool, create_db_pool}, routes::user_routes::create_user_routes, utils::env::{get_value_and_stop_if_not_exists, load_env}};

mod db;
mod models;
mod repositories;
mod schema;
mod utils;
mod services;
mod dtos;
mod controllers;
mod routes;

static IP_PORT_KEY: &'static str = "IP_PORT";

#[tokio::main(flavor = "current_thread")]
async fn main() {
    load_env();
    let db_conection = create_db_pool();
    let addr = get_value_and_stop_if_not_exists(IP_PORT_KEY.to_string());

    let app = Router::new()
        .merge(create_user_routes())
        .with_state(db_conection);

    let listener = tokio::net::TcpListener
        ::bind(addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
