use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
pub enum TodoStatus {
    Incomplete,
    Complete,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Todo {
    id: u16,
    description: String,
    status: TodoStatus,
}
