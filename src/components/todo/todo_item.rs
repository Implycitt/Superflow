use dioxus::prelude::*;

use crate::models::todo::Todo;

#[component]
pub fn AddTodoModal(mut todo: Signal<Todo>) -> Element {
    let current = todo.read();
    rsx! {
      div {}
    }
}
