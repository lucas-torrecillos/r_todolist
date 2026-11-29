use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize, Serialize, FromRow, Clone, Debug)]
pub struct TodoList {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTodo {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTodo {
    pub title: String,
    pub description: String,
    pub done: bool,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct EditTodo {
    pub title: Option<String>,
    pub description: Option<String>,
    pub done: Option<bool>,
    pub status: Option<String>,
}
