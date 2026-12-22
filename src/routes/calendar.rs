use dioxus::prelude::*;

use crate::components::calendar::{calendar_sidebar::CalendarSidebar, main_calendar::Calendar};
use crate::models::calendar::CalendarMonth;

#[component]
pub fn CalendarView() -> Element {
    let calendar = use_signal(CalendarMonth::default);

    rsx! {
        main {
            div { class: "calendar-layout",
                CalendarSidebar { calendar }
                Calendar { calendar }
            }
        }
    }
}
