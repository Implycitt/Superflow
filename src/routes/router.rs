use dioxus::prelude::*;

use crate::routes::home::Home;

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Home,

    #[route("/test")]
    Test,
}

#[component]
fn Test() -> Element {
    rsx! { "Welcome to test page!" }
}
