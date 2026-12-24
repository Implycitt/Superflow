use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

use crate::helpers::wasm::invoke;
use crate::models::todo::{AddTodoArgs, Todo};

pub async fn add_todo(description: String) -> Result<(), String> {
    let args = serde_wasm_bindgen::to_value(&AddTodoArgs { description })
        .map_err(|e| format!("failed to serialize: {:?}", e))?;

    invoke("add_todo", args)
        .await
        .map_err(|e| format!("failed to add to database{:?}", e))?;

    Ok(())
}

pub async fn get_todos() -> Result<Vec<Todo>, String> {
    let todos = invoke("get_todos", JsValue::NULL)
        .await
        .map_err(|e| format!("tauri failed invoke: {:?}", e))?;

    serde_wasm_bindgen::from_value::<Vec<Todo>>(todos)
        .map_err(|e| format!("failed to deserialize: {:?}", e))
}
