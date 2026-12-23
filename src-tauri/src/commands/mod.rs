pub mod database;
pub mod time;

pub fn handler() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        database::add_todo,
        database::get_todos,
        database::update_todo,
        database::delete_todo,
        time::get_time,
    ]
}
