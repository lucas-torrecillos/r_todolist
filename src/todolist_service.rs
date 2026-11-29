use crate::todolist_database;
use crate::todolist_entity::{CreateTodo, EditTodo, TodoList, UpdateTodo};
use sqlx::PgPool;

pub async fn get_todos(database: &PgPool) -> Result<Vec<TodoList>, sqlx::Error> {
    todolist_database::get_todos(database).await
}

pub async fn add_todo(database: &PgPool, todo: CreateTodo) -> Result<TodoList, sqlx::Error> {
    let done = false;
    let status = String::from("pending");

    todolist_database::add_todo(database, todo, done, status).await
}

pub async fn get_todo(database: &PgPool, id: i64) -> Result<Option<TodoList>, sqlx::Error> {
    todolist_database::get_todo(database, id).await
}

pub async fn remove_todo(database: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    todolist_database::remove_todo(database, id).await
}

pub async fn update_todo(
    database: &PgPool,
    id: i64,
    todo: UpdateTodo,
) -> Result<Option<TodoList>, sqlx::Error> {
    todolist_database::update_todo(database, id, todo).await
}

pub async fn edit_todo(
    database: &PgPool,
    id: i64,
    todo: EditTodo,
) -> Result<Option<TodoList>, sqlx::Error> {
    todolist_database::edit_todo(database, id, todo).await
}
