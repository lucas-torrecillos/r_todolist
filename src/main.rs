use crate::todolist_api::create_router;
use crate::todolist_database::{connect_database, init_database};

mod todolist_api;
mod todolist_database;
mod todolist_service;
mod todolist_entity;

#[tokio::main]
async fn main() {
    //To use the .env variables
    dotenvy::dotenv().ok();

    //Connexion with the database
    let database = connect_database()
        .await
        .expect("Failed to connect to PostgreSQL");

    println!("Connected to PostgreSQL");

    init_database(&database)
        .await
        .expect("Failed to migrate database");
    println!("Database initialized");

    //Launching API REST and its webhook
    create_router(database).await;
}