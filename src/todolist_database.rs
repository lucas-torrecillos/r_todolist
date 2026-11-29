use sqlx::PgPool;
use std::env;
use crate::todolist_entity::TodoList;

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
