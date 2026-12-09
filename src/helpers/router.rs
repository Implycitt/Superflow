use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
  #[route("/")]
  Home,

  #[route("/test")]
  Test,
}

#[component]
fn Home() -> Element {
  rsx! {
    "Welcome to home page!"
    Link { to: Route::Test, "Go to Test" }
  }
}

#[component]
fn Test() -> Element {
  rsx! { "Welcome to test page!" }
}