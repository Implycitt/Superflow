use dioxus::prelude::*;

use crate::models::calendar::CalendarMonth;

#[component]
pub fn Calendar(mut calendar: Signal<CalendarMonth>) -> Element {
    let current = calendar.read();
    rsx! {
      main {
        div { class: "calendar",
          for week in current.grid.chunks(7) {
            div { class: "week",
              for day in week {
                div { class: "day",
                  if let Some(d) = day {
                    "{d}"
                  }
                }
              }
            }
          }
        }
      }
    }
}
