use chrono::prelude::*;

#[tauri::command]
pub fn get_time() -> String {
    Local::now().format("%H:%M:%S").to_string()
}
