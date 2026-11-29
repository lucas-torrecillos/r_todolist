use sqlx::PgPool;
use crate::todolist_database;
use crate::todolist_entity::TodoList;

pub async fn get_todos(
    database: &PgPool
) -> Result<Vec<TodoList>, sqlx::Error> {
    todolist_database::get_todos(database).await
}