use dioxus::prelude::*;
use dioxus_icons::lucide::{Save, X};

use crate::{
    helpers::todo::{add_todo, get_todos},
    models::todo::Todo,
};

#[component]
pub fn AddTodoModal(
    mut is_open: Signal<bool>,
    mut todos: Signal<Vec<Todo>>,
    mut error_msg: Signal<Option<String>>,
) -> Element {
    let mut description = use_signal(|| String::new());

    rsx! {
        if is_open() {
            div { class: "add-modal", onclick: move |_| is_open.set(false),

                div {
                    class: "modal-content",
                    onclick: move |evt| evt.stop_propagation(),
                    h2 { "New Todo" }
                    input {
                        r#type: "text",
                        placeholder: "Enter todo...",
                        value: "{description}",
                        oninput: move |evt| description.set(evt.value()),
                    }
                }

                div { class: "modal-actions",
                    button {
                        class: "modal-cancel",
                        onclick: move |_| is_open.set(false),
                        X { size: 18 }
                    }
                    button {
                        class: "modal-save",
                        onclick: move |_| async move {
                            match add_todo(description()).await {
                                Ok(()) => {
                                    match get_todos().await {
                                        Ok(fetched) => todos.set(fetched),
                                        Err(err) => error_msg.set(Some(err)),
                                    }
                                    description.set(String::new());
                                    is_open.set(false);
                                }
                                Err(err) => {
                                    error_msg.set(Some(err));
                                    is_open.set(false);
                                }
                            }
                        },
                        Save { size: 18 }
                    }
                }
            }
        }
    }
}
