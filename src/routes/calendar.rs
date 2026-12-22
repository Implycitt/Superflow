use dioxus::prelude::*;

use crate::components::calendar::{main_calendar::Calendar, calendar_todo::CalendarTodo};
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
