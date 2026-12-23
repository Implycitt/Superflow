use futures::TryStreamExt;
use sqlx::{Pool, Sqlite, migrate::MigrateDatabase, sqlite::SqlitePoolOptions};
use tauri::{App, Manager as _};

use crate::models::todo::{Todo, TodoStatus};

pub type Db = Pool<Sqlite>;

pub struct AppState {
    pub(crate) db: Db,
}

pub async fn setup_db(app: &App) -> Db {
    let mut path = app.path().app_data_dir().expect("Failed to get data_dir");

    match std::fs::create_dir_all(path.clone()) {
        Ok(_) => {}
        Err(err) => {
            panic!("Error creating directory {}", err);
        }
    };

    path.push("data.sqlite");

    Sqlite::create_database(
        format!(
            "sqlite:{}",
            path.to_str().expect("path should be something")
        )
        .as_str(),
    )
    .await
    .expect("failed to create database");

    let db = SqlitePoolOptions::new()
        .connect(path.to_str().unwrap())
        .await
        .unwrap();

    sqlx::migrate!("./migrations").run(&db).await.unwrap();

    db
}

#[tauri::command]
pub async fn add_todo(state: tauri::State<'_, AppState>, description: &str) -> Result<(), String> {
    let db = &state.db;

    let query = "INSERT INTO todos (description, status) VALUES (?1, ?2)";

    sqlx::query(query)
        .bind(description)
        .bind(TodoStatus::Incomplete)
        .execute(db)
        .await
        .map_err(|e| format!("Error saving todo: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn get_todos(state: tauri::State<'_, AppState>) -> Result<Vec<Todo>, String> {
    let db = &state.db;

    let query = "SELECT * FROM todos";

    let todos: Vec<Todo> = sqlx::query_as::<_, Todo>(query)
        .fetch(db)
        .try_collect()
        .await
        .map_err(|e| format!("Error saving todo: {}", e))?;

    Ok(todos)
}

#[tauri::command]
pub async fn update_todo(state: tauri::State<'_, AppState>, todo: Todo) -> Result<(), String> {
    let db = &state.db;

    let query = "UPDATE todos SET description = ?1, status = ?2 WHERE id = ?3";

    sqlx::query(query)
        .bind(todo.description)
        .bind(todo.status)
        .bind(todo.id)
        .execute(db)
        .await
        .map_err(|e| format!("Error saving todo: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn delete_todo(state: tauri::State<'_, AppState>, id: u16) -> Result<(), String> {
    let db = &state.db;

    let query = "DELETE FROM todos WHERE id = ?1";

    sqlx::query(query)
        .bind(id)
        .execute(db)
        .await
        .map_err(|e| format!("Error saving todo: {}", e))?;

    Ok(())
}
