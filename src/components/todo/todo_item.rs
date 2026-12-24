use dioxus::prelude::*;

use crate::models::todo::Todo;

#[component]
pub fn TodoItem(mut todo: Signal<Todo>) -> Element {
    let current = todo.read();
    rsx! {
      div {}
    }
}
