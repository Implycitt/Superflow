#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::routes::router::Route;

static MAIN_CSS: Asset = asset!("/assets/styles/main.css");
static COMPONENTS_CSS: Asset = asset!("/assets/styles/components.css");
static ROUTES_CSS: Asset = asset!("/assets/styles/routes.css");
static FIRA_CODE: Asset = asset!("/assets/fonts/FiraCode-VF.woff2");

#[component]
pub fn App() -> Element {
    rsx! {
        document::Style {
            {
                format!(
                    r#"
                    @font-face {{
                        font-family: "FiraCode";
                        src: url("{FIRA_CODE}") format("woff2-variations"), url("{FIRA_CODE}") format("woff2");
                        font-weight: 300 700;
                        font-style: normal;
                        font-display: swap;
                    }}
                    "#,
                )
            }
        }
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: COMPONENTS_CSS }
        document::Stylesheet { href: ROUTES_CSS }
        Router::<Route> {}
    }
}
