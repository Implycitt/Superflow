use chrono::{self, Datelike, Local, NaiveDate};

use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

static COMPONENTS_CSS: Asset = asset!("/assets/styles/components.css");

fn get_days_in_month(year: i32, month: u32) -> Option<u32> {
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };

    next_month
        .and_then(|date| date.pred_opt())
        .map(|last_day| last_day.day())
}

#[component]
pub fn Calendar() -> Element {
    let mut grid = Vec::new();
    let year = Local::now().year();
    let month = Local::now().month();
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let days_in_month = get_days_in_month(year, month).unwrap() as i32;
    let start_offset = first.weekday().num_days_from_monday() as usize;

    for _ in 0..start_offset {
        grid.push(None);
    }

    for day in 1..=days_in_month {
        grid.push(Some(day));
    }

    rsx! {
      document::Stylesheet { href: COMPONENTS_CSS }
      main {
        div { class: "calendar",
          for week in grid.chunks(7) {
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
