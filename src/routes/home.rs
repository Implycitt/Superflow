use dioxus::prelude::*;

use crate::components::time;

#[component]
pub fn Home() -> Element {
    rsx! {
      main { time::Time {} }
    }
}
