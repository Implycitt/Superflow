use dioxus::prelude::*;

use crate::components::time;

#[component]
pub fn HomeView() -> Element {
    rsx! {
      main { time::Time {} }
    }
}
