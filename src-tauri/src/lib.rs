// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use chrono::prelude::*;

#[tauri::command]
fn get_time() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_time])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
