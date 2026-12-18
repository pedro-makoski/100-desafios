use diesel::{
    OptionalExtension, QueryDsl, RunQueryDsl, SelectableHelper, TextExpressionMethods,
    associations::HasTable,
};
use uuid::Uuid;

use crate::{
    db::DbConn,
    error::app_error::AppError,
    models::{
        teacher::{Teacher, TeacherPayload, TeacherWithUser},
        users::{Users, UsersPayload},
    },
    repositories::user_repository::post_user,
    schema::{
        aluno::table,
        teacher::{self, dsl::*},
        users,
    },
    utils::{
        coringate::coringate,
        pagination::{Pagination, PaginationProps},
    },
};

pub fn post_teacher(
    teacher_data: TeacherPayload,
    user_payload: UsersPayload,
    conn: &mut DbConn,
) -> Result<Teacher, AppError> {
    let user = post_user(user_payload, conn)?;

    let teacher_data_with_user_id = Teacher {
        area: teacher_data.area,
        user_id: user.id,
    };

    diesel::insert_into(teacher::table)
        .values(&teacher_data_with_user_id)
        .returning(Teacher::as_returning())
        .get_result(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}

pub fn get_teacher_by_id(teacher_id: Uuid, conn: &mut DbConn) -> Result<TeacherWithUser, AppError> {
    let res = teacher::table
        .find(teacher_id)
        .inner_join(users::table)
        .select((Teacher::as_select(), Users::as_select()))
        .first::<(Teacher, Users)>(conn)
        .optional()
        .map_err(|e| AppError::new_internal_server_error(Some(e)))?;

    match res {
        Some((teacher_data, user)) => Ok(TeacherWithUser {
            teacher: teacher_data,
            user,
        }),
        None => Err(AppError::new_not_found_error()),
    }
}

pub fn list_teachers(
    page: i64,
    search: &String,
    conn: &mut DbConn,
) -> Result<Pagination<TeacherWithUser>, AppError> {
    let pagination = PaginationProps::new(Some(page));

    let query = || {
        teacher::table
            .inner_join(users::table)
            .filter(users::name_user.like(coringate(search)))
            .into_boxed()
    };

    let count = query()
        .execute(conn)
        .map_err(|e| AppError::new_internal_server_error(Some(e)))? as i64;

    query()
        .select((Teacher::as_select(), Users::as_select()))
        .limit(pagination.page_size)
        .offset(pagination.calculate_offset())
        .load::<(Teacher, Users)>(conn)
        .map(|data| Pagination {
            data: data
                .iter()
                .map(|v| TeacherWithUser {
                    teacher: v.0,
                    user: v.1.clone(),
                })
                .collect(),
            total_elements: count,
            total_pages: pagination.get_total_pages(count),
            page: pagination.page,
            size_page: pagination.page_size,
        })
        .map_err(|e| AppError::new_internal_server_error(Some(e)))
}
