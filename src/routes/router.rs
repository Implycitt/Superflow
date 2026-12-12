use dioxus::prelude::*;

use crate::routes::{home::Home, settings::Settings};

static COMPONENTS_CSS: Asset = asset!("/assets/styles/components.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[layout(Toolbar)]
    #[route("/")]
    Home {},

    #[route("/settings")]
    Settings {},
}

#[component]
pub fn Toolbar() -> Element {
    rsx! {
        document::Stylesheet { href: COMPONENTS_CSS }
        div { class: "toolbar",
            Link { to: Route::Home {}, "Home" }
            Link { to: Route::Settings {}, "Settings" }
        }
        Outlet::<Route> {}
    }
}
