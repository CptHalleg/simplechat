use dioxus::prelude::*;

#[component]
pub fn Body(children: Element) -> Element {
    rsx! {
        div {
            class: "body",
            {children}
        }
    }
}
