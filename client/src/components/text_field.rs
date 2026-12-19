use dioxus::prelude::*;
use std::str::FromStr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputType {
    Text,
    Password,
}

impl InputType {
    fn as_html_value(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Password => "password",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Autocomplete {
    Name,
    CurrentPassword,
    NewPassword,
}

impl Autocomplete {
    fn as_html_value(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::CurrentPassword => "current-password",
            Self::NewPassword => "new-password",
        }
    }
}

#[component]
pub fn TextField(
    placeholder: String,
    input_type: InputType,
    autocomplete: Autocomplete,
    current_value: Signal<String>,
    error: ReadSignal<Option<String>>,
) -> Element {
    rsx! {
        div {
            class: "text-field-container",
            input {
                value: current_value(),
                class:
                    match error.read().as_ref() {
                        Some(_) =>
                            "text-field basic-element text-field-error",
                        None =>
                            "text-field basic-element",
                    },
                r#type: input_type.as_html_value(),
                placeholder: "{placeholder}",
                autocomplete: autocomplete.as_html_value(),
                oninput: move |event| current_value.set(event.value()),
                p {"test"}
            }
            ErrorMessage {error: error}
        }
    }
}

#[component]
fn ErrorMessage(error: ReadSignal<Option<String>>) -> Element {
    rsx! {
        if let Some(message) = error() {
            p { class: "error-banner", role: "alert", "{message}" }
        }
    }
}
