use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::helpers::wasm::set_timeout;

pub async fn sleep_ms(millis: u32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let closure = Closure::once(move || {
            let _ = resolve.call0(&JsValue::NULL);
        });
        set_timeout(&closure, millis);
        closure.forget();
    });
    let _ = JsFuture::from(promise).await;
}
