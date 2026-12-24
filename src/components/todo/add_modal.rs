use dioxus::prelude::*;

#[component]
pub fn AddTodoModal(mut is_open: Signal<bool>) -> Element {
    rsx! {
        if is_open() {
            div { class: "add-modal", onclick: move |_| is_open.set(false),
                div {
                    class: "modal-content",
                    onclick: move |evt| evt.stop_propagation(),
                    h2 { "New Todo" }

                    div { class: "modal-actions",
                        button { onclick: move |_| is_open.set(false), "cancel" }
                        button {
                            class: "modal-save",
                            onclick: move |_| {
                                is_open.set(false);
                            },
                            "save"
                        }
                    }
                }
            }
        }
    }
}
