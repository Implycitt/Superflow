use dioxus::prelude::*;

use crate::components::calendar::Calendar;

#[component]
pub fn CalendarView() -> Element {
    rsx! {
        main { Calendar {} }
    }
}
