use dioxus::prelude::*;
use dioxus_icons::lucide::{Trash, Archive, Pencil, StickyNote};

use crate::models::todo::Todo;

#[component]
pub fn TodoItem(mut todos: Signal<Vec<Todo>>, index: usize) -> Element {
    let mut checked = use_signal(|| false);
    let todo = todos.read()[index].clone();

    rsx! {
      div { class: "task",
        input {
          class: "task-check",
          r#type: "checkbox",
          checked: checked(),
          onchange: move |_| checked.set(!checked()),
        }

        p { "{todo.description}" }

        div { class: "task-buttons",

          button { class: "task-subtask",
            StickyNote { size: 18 }
          }

          button { class: "task-edit",
            Pencil { size: 18 }
          }

          button { class: "task-archive",
            Archive { size: 18 }
          }

          button {
            class: "task-delete",
            onclick: move |_| async move {
                //match todo_delete().await {}
                todos.write().remove(index);
            },
            Trash { size: 18 }
          }
        }
      }
    }
}
