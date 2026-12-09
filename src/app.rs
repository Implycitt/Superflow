#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::time;

static CSS: Asset = asset!("/assets/styles/main.css");

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }

        main { time::Time {} }
    }
}
