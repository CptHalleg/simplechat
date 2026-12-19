use dioxus::prelude::*;
use dioxus_desktop::{Config, WindowBuilder};

mod components;

use crate::components::button::PrimaryButton;
use crate::components::container::Body;
use components::ModeSwitch;
use components::text_field::{Autocomplete, InputType, TextField};

#[derive(Clone, Debug)]
struct AuthSubmission {
    name: String,
    password: String,
}

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(Config::new().with_window(WindowBuilder::new().with_decorations(false)))
        .launch(App);
}

#[component]
fn Register(on_submit: EventHandler<AuthSubmission>) -> Element {
    let server = use_signal(|| String::from("localhost"));
    let name = use_signal(String::new);
    let password = use_signal(String::new);
    let confirm_password = use_signal(String::new);

    rsx! {
        Body {
            TextField {
                placeholder: "Server",
                input_type: InputType::Text,
                autocomplete: Autocomplete::Name,
                current_value: server,
            }
            TextField {
                placeholder: "Username",
                input_type: InputType::Text,
                autocomplete: Autocomplete::Name,
                current_value: name,
            }
            TextField {
                placeholder: "Password",
                input_type: InputType::Password,
                autocomplete: Autocomplete::NewPassword,
                current_value: password,
            }
            TextField {
                placeholder: "Confirm Password",
                input_type: InputType::Password,
                autocomplete: Autocomplete::NewPassword,
                current_value: confirm_password,
            }
            PrimaryButton {
                label: "Create account",
                onclick: move |_| {
                    on_submit.call(AuthSubmission {
                        name: name(),
                        password: password(),
                    })
                },
            }
        }
    }
}

#[component]
fn Login(on_submit: EventHandler<AuthSubmission>) -> Element {
    let server = use_signal(|| String::from("localhost"));
    let name = use_signal(String::new);
    let password = use_signal(String::new);

    let error = use_signal(|| Some("Ouchie owie error".into()));

    rsx! {
        Body {
            TextField {
                placeholder: "Server",
                input_type: InputType::Text,
                autocomplete: Autocomplete::Name,
                current_value: server,
                error: error
            }
            TextField {
                placeholder: "Username",
                input_type: InputType::Text,
                autocomplete: Autocomplete::Name,
                current_value: name,
            }
            TextField {
                placeholder: "Password",
                input_type: InputType::Password,
                autocomplete: Autocomplete::CurrentPassword,
                current_value: password,
            }
            PrimaryButton {
                label: "Sign in",
                onclick: move |_| {
                    on_submit.call(AuthSubmission {
                        name: name (),
                        password: password(),
                    })
                },
            }
        }
    }
}

#[component]
fn App() -> Element {
    let is_registering = use_signal(|| false);
    let mut notice = use_signal(String::new);

    rsx! {
        style {{
            concat!(
                include_str!("./style.css"),
                include_str!("./theme.css"),
            )
        }}
        main {
            class: "auth-background",
            section {
                class: "auth-card",
                Body {
                    ModeSwitch {
                        options: vec![("Login".into(),false),("Register".into(),true)],
                        current_value: is_registering
                    }
                    if is_registering() {
                        Register {
                            on_submit: move |credentials: AuthSubmission| {
                                notice.set(format!("register {:#?}", credentials))
                            },
                        }
                    } else {
                        Login {
                            on_submit: move |credentials: AuthSubmission| {
                                notice.set(format!("login {:#?}", credentials))
                            },
                        }
                    }
                }
            }
        }
    }
}
