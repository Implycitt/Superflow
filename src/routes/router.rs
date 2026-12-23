use dioxus::prelude::*;
use dioxus_icons::lucide::{Calendar, House, ListTodo, Settings};

use crate::routes::{
    calendar::CalendarView, home::HomeView, settings::SettingsView, todo::TodoView,
};

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[layout(Toolbar)]
    #[route("/")]
    HomeView {},

    #[route("/calendar")]
    CalendarView {},

    #[route("/todo")]
    TodoView {},

    #[route("/settings")]
    SettingsView {},
}

#[component]
pub fn Toolbar() -> Element {
    rsx! {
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
                aria_label: "Calendar",
                Calendar { size: 22 }
            }
            Link {
                to: Route::TodoView {},
                active_class: "active",
                aria_label: "Todo",
                ListTodo { size: 22 }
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
