use dioxus::prelude::*;
use dioxus_icons::lucide::{Calendar, House, Settings};

use crate::routes::{calendar_view::CalendarView, home::HomeView, settings::SettingsView};

static COMPONENTS_CSS: Asset = asset!("/assets/styles/components.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[layout(Toolbar)]
    #[route("/")]
    HomeView {},

    #[route("/settings")]
    SettingsView {},

    #[route("/calendar")]
    CalendarView {},
}

#[component]
pub fn Toolbar() -> Element {
    rsx! {
        document::Stylesheet { href: COMPONENTS_CSS }
        div { class: "toolbar",
            Link {
                to: Route::HomeView {},
                active_class: "active",
                aria_label: "Home",
                House { size: 22 }
            }
            Link {
                to: Route::CalendarView {},
                active_class: "active",
                aria_label: "Home",
                Calendar { size: 22 }
            }
            Link {
                to: Route::SettingsView {},
                active_class: "active",
                aria_label: "Settings",
                Settings { size: 22 }
            }
        }
        Outlet::<Route> {}
    }
}
