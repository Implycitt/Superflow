#![allow(non_snake_case)]

use dioxus::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

static CSS: Asset = asset!("/assets/styles.css");

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name= invoke)]
    async fn invoke_without_args(cmd: &str) -> JsValue;

    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(closure: &Closure<dyn FnMut()>, millis: u32) -> i32;
}

async fn fetch_time() -> String {
    let time = invoke("get_time", JsValue::NULL).await;
    time.as_string().unwrap_or_else(|| "Failed to parse".to_string())
}

async fn sleep_ms(millis: u32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let closure = Closure::once(move || {
            let _ = resolve.call0(&JsValue::NULL);
        });
        set_timeout(&closure, millis);
        closure.forget();
    });
    let _ = JsFuture::from(promise).await;
}

#[component]
pub fn App() -> Element {
    let mut time = use_signal(|| "Loading...".to_string());

    use_future(move || async move {
        loop {
            let current = fetch_time().await;
            time.set(current);
            sleep_ms(1000).await;
        }
    });

    rsx! {
        link { rel: "stylesheet", href: CSS }
        main {
            p { "{time}" }
        }
    }
}
