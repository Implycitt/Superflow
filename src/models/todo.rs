use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Todo {
    pub id: u16,
    pub description: String,
    pub status: TodoStatus,
}

#[derive(Deserialize, Debug, Clone, Default, PartialEq)]
pub enum TodoStatus {
    Complete,
    #[default]
    Incomplete,
}

#[derive(Serialize)]
pub struct AddTodoArgs {
    pub description: String,
}
