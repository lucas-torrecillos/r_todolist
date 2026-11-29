use sqlx::PgPool;
use std::env;

pub async fn connect_database() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    PgPool::connect(&database_url).await
}

pub async fn init_database(database: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./sql").run(database).await
}
