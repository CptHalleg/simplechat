use dioxus::prelude::*;

pub mod button;
pub mod container;
pub mod text;
pub mod text_field;

#[component]
pub fn ModeSwitch<T>(options: Vec<(String, T)>, mut current_value: Signal<T>) -> Element
where
    T: 'static + Clone + Eq,
{
    rsx! {
        div { class: "tab-outer",
            div { class: "tab-inner",
                for (title, value) in options {
                    ModeButton {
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
pub fn ModeButton(label: String, selected: bool, onclick: EventHandler<MouseEvent>) -> Element {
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
