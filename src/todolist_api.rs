use crate::todolist_entity::{CreateTodo, EditTodo, TodoList, UpdateTodo};
use crate::todolist_service;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use sqlx::PgPool;
use std::process::exit;

pub async fn create_router(database: PgPool) {
    let todo_router = Router::new()
        .route("/", get(ping))
        .route("/todo", post(add_todo).get(get_todos))
        .route(
            "/todo/{id}",
            get(get_todo)
                .delete(remove_todo)
                .patch(edit_todo)
                .put(update_todo),
        )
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

pub async fn get_todos(State(database): State<PgPool>) -> Result<Json<Vec<TodoList>>, StatusCode> {
    match todolist_service::get_todos(&database).await {
        Ok(todos) => Ok(Json(todos)),
        Err(error) => {
            eprintln!("Database error: {error}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn add_todo(
    State(database): State<PgPool>,
    Json(todo): Json<CreateTodo>,
) -> Result<(StatusCode, Json<TodoList>), StatusCode> {
    match todolist_service::add_todo(&database, todo).await {
        Ok(todo) => Ok((StatusCode::CREATED, Json(todo))),
        Err(error) => {
            eprintln!("Database error: {error}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_todo(
    State(database): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<TodoList>, StatusCode> {
    match todolist_service::get_todo(&database, id).await {
        Ok(Some(todo)) => Ok(Json(todo)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(error) => {
            eprintln!("Database error: {error}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn remove_todo(
    State(database): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    match todolist_service::remove_todo(&database, id).await {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(error) => {
            eprintln!("Database error: {error}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn update_todo(
    State(database): State<PgPool>,
    Path(id): Path<i64>,
    Json(todo): Json<UpdateTodo>,
) -> Result<Json<TodoList>, StatusCode> {
    match todolist_service::update_todo(&database, id, todo).await {
        Ok(Some(todo)) => Ok(Json(todo)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(error) => {
            eprintln!("Database error: {error}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn edit_todo(
    State(database): State<PgPool>,
    Path(id): Path<i64>,
    Json(todo): Json<EditTodo>,
) -> Result<Json<TodoList>, StatusCode> {
    match todolist_service::edit_todo(&database, id, todo).await {
        Ok(Some(todo)) => Ok(Json(todo)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(error) => {
            eprintln!("Database error: {error}");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
