use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

use crate::helpers::timing::sleep_ms;
use crate::helpers::wasm::invoke;

async fn fetch_time() -> String {
    let time = invoke("get_time", JsValue::NULL).await;
    time.as_string()
        .unwrap_or_else(|| "Failed to parse".to_string())
}

#[component]
pub fn Time() -> Element {
    let mut time = use_signal(|| "Loading...".to_string());

    use_future(move || async move {
        loop {
            let current = fetch_time().await;
            time.set(current);
            sleep_ms(1000).await;
        }
    });

    rsx! {
        div { class: "time", "{time}" }
    }
}
