use dioxus::prelude::*;

use crate::components::calendar::{calendar_todo::CalendarTodo, main_calendar::Calendar};
use crate::models::calendar::CalendarMonth;

#[component]
pub fn CalendarView() -> Element {
    let calendar = use_signal(CalendarMonth::default);

    rsx! {
        main {
            div { class: "calendar-layout",
                Calendar { calendar }
                CalendarTodo { calendar }
            }
        }
    }
}
