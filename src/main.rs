use crate::todolist_api::create_router;

mod todolist_api;
mod todolist_database;
mod todolist_service;
mod todolist_entity;

#[tokio::main]
async fn main() {
    create_router().await;
}