use crate::todolist_entity::{CreateTodo, EditTodo, TodoList, UpdateTodo};
use sqlx::PgPool;
use std::env;

pub async fn connect_database() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    PgPool::connect(&database_url).await
}

pub async fn init_database(database: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./sql").run(database).await
}

pub async fn get_todos(database: &PgPool) -> Result<Vec<TodoList>, sqlx::Error> {
    sqlx::query_as::<_, TodoList>("SELECT * FROM todos")
        .fetch_all(database)
        .await
}

pub async fn add_todo(
    database: &PgPool,
    todo: CreateTodo,
    done: bool,
    status: String,
) -> Result<TodoList, sqlx::Error> {
    sqlx::query_as::<_, TodoList>(
        "INSERT INTO todos (title, description, done, status)
         VALUES ($1, $2, $3, $4)
         RETURNING *",
    )
    .bind(todo.title)
    .bind(todo.description)
    .bind(done)
    .bind(status)
    .fetch_one(database)
    .await
}

pub async fn get_todo(database: &PgPool, id: i64) -> Result<Option<TodoList>, sqlx::Error> {
    sqlx::query_as::<_, TodoList>("SELECT * FROM todos WHERE id = $1")
        .bind(id)
        .fetch_optional(database)
        .await
}

pub async fn remove_todo(database: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM todos WHERE id = $1")
        .bind(id)
        .execute(database)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn update_todo(
    database: &PgPool,
    id: i64,
    todo: UpdateTodo,
) -> Result<Option<TodoList>, sqlx::Error> {
    sqlx::query_as::<_, TodoList>(
        "UPDATE todos
         SET title = $1,
             description = $2,
             done = $3,
             status = $4
         WHERE id = $5
         RETURNING *",
    )
    .bind(todo.title)
    .bind(todo.description)
    .bind(todo.done)
    .bind(todo.status)
    .bind(id)
    .fetch_optional(database)
    .await
}

pub async fn edit_todo(
    database: &PgPool,
    id: i64,
    todo: EditTodo,
) -> Result<Option<TodoList>, sqlx::Error> {
    sqlx::query_as::<_, TodoList>(
        "UPDATE todos
         SET title = COALESCE($1, title),
             description = COALESCE($2, description),
             done = COALESCE($3, done),
             status = COALESCE($4, status)
         WHERE id = $5
         RETURNING *",
    )
    .bind(todo.title)
    .bind(todo.description)
    .bind(todo.done)
    .bind(todo.status)
    .bind(id)
    .fetch_optional(database)
    .await
}
