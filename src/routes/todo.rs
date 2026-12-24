use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;

use crate::components::todo::add_modal::AddTodoModal;
use crate::helpers::todo::get_todos;
use crate::models::todo::Todo;

#[component]
pub fn TodoView() -> Element {
    let mut todos = use_signal(Vec::<Todo>::new);
    let mut error_msg = use_signal(|| None::<String>);
    let mut show_modal = use_signal(|| false);

    use_future(move || async move {
        match get_todos().await {
            Ok(fetched) => todos.set(fetched),
            Err(err) => error_msg.set(Some(err)),
        }
    });

    rsx! {
        main {
            if let Some(err) = error_msg() {
                p { class: "error", "{err}" }
            }

            ul {
                for todo in todos.read().iter() {
                    li { key: "{todo.id}", "{todo.description}" }
                }
            }

            button { class: "add-todo", onclick: move |_| show_modal.set(true),
                Plus { size: 18 }
                "Add todo"
            }

            AddTodoModal { is_open: show_modal, todos, error_msg }
        }
    }
}
