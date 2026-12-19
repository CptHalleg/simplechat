use dioxus::prelude::*;

#[component]
pub fn PrimaryButton(label: String, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button {
            class: "primary-button button basic-element",
            r#type: "button",
            onclick: move |event| onclick.call(event),
            "{label}"
        }
    }
}
