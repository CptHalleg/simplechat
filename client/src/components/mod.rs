use dioxus::prelude::*;

pub mod button;
pub mod container;
pub mod text;
pub mod text_field;

#[component]
pub fn Tabs<T>(options: Vec<(String, T)>, mut current_value: Signal<T>) -> Element
where
    T: 'static + Clone + Eq,
{
    rsx! {
        div { class: "tabs-outer",
            div { class: "tabs-inner",
                for (title, value) in options {
                    TabButton {
                        label: title,
                        selected: current_value() == value,
                        onclick: move |_| current_value.set(value.clone()),
                    }
                }
            }
        }
    }
}

#[component]
pub fn TabButton(label: String, selected: bool, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button {
            class: "tab-button",
            r#type: "button",
            role: "tab",
            "aria-selected": selected,
            onclick: move |event| onclick.call(event),
            "{label}"
        }
    }
}
