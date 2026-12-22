use dioxus::prelude::*;

use crate::models::calendar::CalendarMonth;

#[component]
pub fn CalendarSidebar(calendar: Signal<CalendarMonth>) -> Element {
    //let current = calendar.read();

    rsx! {
      main { class: "sidebar",
        div { class: "todo-sidebar", "todo sidebar" }

        div { class: "calendar-sidebar", "calendar sidebar" }
      }
    }
}
