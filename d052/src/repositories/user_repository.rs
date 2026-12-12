use axum::http::StatusCode;
use diesel::{
    OptionalExtension, PgConnection, QueryDsl, RunQueryDsl, SelectableHelper,
    prelude::ExpressionMethods,
    result::Error as DieselError
};
use uuid::Uuid;

use crate::{
    models::{
        error::AppError,
        pagination::{PaginatedResponse, PaginationParams},
        user::{User, UserPayload},
    },
    schema::users::{self, dsl::*},
};

pub fn new_user(data: UserPayload, conn: &mut PgConnection) -> Result<User, AppError> {
    diesel::insert_into(users::table)
        .values(&data)
        .returning(User::as_returning())
        .get_result(conn)
        .map_err(|_| AppError::new("Erro ao criar usuário", StatusCode::BAD_REQUEST))
}

pub fn update_user(
    user_id: Uuid,
    data_to_save: UserPayload,
    conn: &mut PgConnection,
) -> Result<User, AppError> {
    diesel::update(users.find(user_id))
        .set((
            name_user.eq(&data_to_save.name_user),
            email.eq(&data_to_save.email),
            born_date.eq(&data_to_save.born_date),
        ))
        .returning(User::as_returning())
        .get_result(conn)
        .map_err(|_| AppError::new("Erro ao editar usuário", StatusCode::BAD_REQUEST))
}

pub fn get_user_by_id(user_id: Uuid, conn: &mut PgConnection) -> Result<User, AppError> {
    let res = users
        .find(user_id)
        .select(User::as_select())
        .first(conn)
        .optional();

    match res {
        Ok(v) => match v {
            Some(v) => Ok(v),
            None => Err(AppError::new(
                "Usuário não encontrado",
                StatusCode::NOT_FOUND,
            )),
        },
        Err(_) => Err(AppError::new(
            "Erro ao procurar usuário",
            StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

pub fn exists_user_by_email(email_to_find: &String, conn: &mut PgConnection) -> bool {
    let res = users
        .filter(email.eq(email_to_find))
        .select(users::id)
        .first::<Uuid>(conn);

    match res {
        Ok(_) => true,
        Err(DieselError::NotFound) => false,
        Err(_) => true
    }

}

pub fn get_users(page: i64, conn: &mut PgConnection) -> Result<PaginatedResponse<User>, AppError> {
    let pagination = PaginationParams::new(page);

    let total_items = match users::table.count().get_result(conn) {
        Ok(v) => v,
        Err(e) => {
            return Err(AppError::new(
                "Erro ao consultar tamanho da tabela",
                StatusCode::INTERNAL_SERVER_ERROR,
            ));
        }
    };

    let data = users::table
        .limit(pagination.per_page)
        .offset(pagination.calculate_offset())
        .select(User::as_select())
        .load(conn);

    match data {
        Ok(v) => Ok(PaginatedResponse::<User> {
            data: v,
            page: pagination.page,
            per_page: pagination.per_page,
            total_items,
            total_pages: pagination.calculate_total_pages(total_items),
        }),
        Err(_) => Err(AppError::new(
            "Erro ao consultar os itens",
            StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

pub fn delete_user_in_db(user_id: Uuid, conn: &mut PgConnection) -> Option<AppError> {
    let res = diesel::delete(users.find(user_id))
        .execute(conn);

    match res {
        Ok(_) => None,
        Err(err) => Some(AppError::new("Erro ao deletar usuário", StatusCode::INTERNAL_SERVER_ERROR))
    }
}
