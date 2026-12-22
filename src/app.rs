#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::routes::router::Route;

static MAIN_CSS: Asset = asset!("/assets/styles/main.css");
static COMPONENTS_CSS: Asset = asset!("/assets/styles/components.css");
static ROUTES_CSS: Asset = asset!("/assets/styles/routes.css");

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: COMPONENTS_CSS }
        document::Stylesheet { href: ROUTES_CSS }
        Router::<Route> {}
    }
}
