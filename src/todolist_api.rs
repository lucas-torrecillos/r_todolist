use axum::Router;
use axum::routing::{delete, get, post};
use std::process::exit;
use sqlx::PgPool;

pub async fn create_router(database: PgPool) {

    let todo_router = Router::new()
        .route("/", get(ping))
        .route("/todo", post(add_todo).get(get_todos))
        .route("/todo/{id}", get(get_todo).delete(remove_todo).patch(edit_todo).put(update_todo))
        .with_state(database);

    let webhook = match tokio::net::TcpListener::bind("127.0.0.1:8080").await {
        Ok(x) => x,
        Err(error) => {
            eprintln!("Error in the creation of the listener : {error}\n");
            exit(1);
        }
    };

    match axum::serve(webhook, todo_router).await {
        Ok(x) => x,
        Err(error) => {
            eprintln!("Error in the creation of the server : {error}\n");
            exit(1);
        }
    }
}

pub async fn ping() -> &'static str {
    "Pong!"
}

pub async fn get_todos(){
    todo!();
}

pub async fn add_todo(){
    todo!();
}

pub async fn get_todo(){
    todo!();
}

pub async fn remove_todo(){
    todo!();
}

pub async fn update_todo(){
    todo!();
}

pub async fn edit_todo(){
    todo!();
}