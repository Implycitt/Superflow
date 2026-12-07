#![allow(non_snake_case)]

use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

static CSS: Asset = asset!("/assets/styles.css");

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name= invoke)]
    async fn invoke_without_args(cmd: &str) -> JsValue;
}

async fn fetch_time() -> String {
    let time = invoke("get_time", JsValue::NULL).await;
    time.as_string().unwrap_or_else(|| "Failed to parse".to_string())
}

pub fn App() -> Element {
    let time = use_resource(fetch_time);

    rsx! {
        link { rel: "stylesheet", href: CSS }
        main {
            match &*time.read() {
                Some(t) => rsx! {
                    p { "{t}" }
                },
                None => rsx! {
                    p { "Fetching time..." }
                },
            }
        }
    }
}
