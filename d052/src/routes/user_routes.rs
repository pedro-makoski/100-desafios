use axum::{Router, routing::get};
use crate::{controllers::*, db::DbPool};

pub fn create_user_routes() -> Router<DbPool> {
    Router::new()
        .route("/users", 
            get(list_users::get_users)
                .post(create_user::create_user_controller))
        .route("/users/{id}", 
            get(get_user_by_id::get_user_by_id)
                            .put(get_user_by_id::get_user_by_id)
                            .delete(delete_user::delete_user_controller)
        )
}