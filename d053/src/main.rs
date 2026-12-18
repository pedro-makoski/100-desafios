use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    controllers::{
        aluno_controller::{
            create_aluno_controller, get_aluno_by_id_controller, list_alunos_controller,
        },
        certificate_aluno_controller::{
            create_certificate_aluno_controller, list_aluno_certificates_controller,
        },
        classmate_teacher_controller::{
            create_classmate_teacher_controller, get_classmates_of_teacher_controller,
        },
        teacher_controller::{
            create_teacher_controller, get_teacher_by_id_controller, list_teachers_controller,
        },
        user_controller::{
            create_user_controller, delete_user_controller, get_user_by_id_controller,
            list_users_controller, put_user_controller,
        },
    },
    db::create_db_pool,
    repositories::{
        classmate_teacher_repository::get_classmates_of_teacher,
        teacher_repository::get_teacher_by_id, user_repository::get_user_by_id,
    },
    utils::env::{get_value_and_stop_if_not_exists, load_env},
};

mod controllers;
mod db;
mod dtos;
mod error;
mod models;
mod repositories;
mod schema;
mod services;
mod utils;

static IP_PORT_KEY: &'static str = "IP_PORT";

#[tokio::main(flavor = "current_thread")]
async fn main() {
    load_env();

    let db_conection = create_db_pool();
    let addr = get_value_and_stop_if_not_exists(IP_PORT_KEY.to_string());

    let app = Router::new()
        .route(
            "/user",
            get(list_users_controller).post(create_user_controller),
        )
        .route(
            "/user/{id}",
            get(get_user_by_id_controller)
                .put(put_user_controller)
                .delete(delete_user_controller),
        )
        .route(
            "/teacher",
            get(list_teachers_controller).post(create_teacher_controller),
        )
        .route("/teacher/{id}", get(get_teacher_by_id_controller))
        .route(
            "/classmate",
            get(list_alunos_controller).post(create_aluno_controller),
        )
        .route("/classmate/{id}", get(get_aluno_by_id_controller))
        .route("/certificate", post(create_certificate_aluno_controller))
        .route(
            "/certificate/aluno/{id}",
            get(list_aluno_certificates_controller),
        )
        .route(
            "/teacher/classmate",
            post(create_classmate_teacher_controller),
        )
        .route(
            "/teacher/{id}/classmate",
            get(get_classmates_of_teacher_controller),
        )
        .with_state(db_conection);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
