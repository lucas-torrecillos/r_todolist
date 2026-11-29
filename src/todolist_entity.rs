use serde::{Serialize, Deserialize};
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