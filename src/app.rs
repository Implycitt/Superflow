#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::time;

static CSS: Asset = asset!("/assets/styles.css");

#[component]
pub fn App() -> Element {
    rsx! {
        link { rel: "stylesheet", href: CSS }
        main { time::Time {} }
    }
}
