use crate::components::Tabs;
use crate::components::button::PrimaryButton;
use crate::components::container::Body;
use crate::components::text_field::{Autocomplete, InputType, TextField};
use crate::store::ProfileServer;
use dioxus::prelude::*;
use shared::concrete::profile_endpoints::LoginEndpoint;
use shared::payloads::InCreateUser;

#[derive(Clone, Debug)]
struct AuthSubmission {
    name: String,
    password: String,
}

#[component]
fn Register(on_submit: EventHandler<AuthSubmission>) -> Element {
    let server = use_signal(|| String::from("localhost"));

    let name = use_signal(String::new);
    let mut name_error = use_signal(|| Some(String::new()));

    let password = use_signal(String::new);

    let confirm_password = use_signal(String::new);
    let mut confirm_password_error = use_signal(|| Some(String::new()));

    use_effect(move || {
        if name.read().len() < 5 {
            name_error.set(Some("Name to short".into()));
        } else {
            name_error.set(None);
        }
    });

    use_effect(move || {
        if confirm_password.read().as_str() == password.read().as_str() {
            confirm_password_error.set(None);
        } else {
            confirm_password_error.set(Some("Passwords have to match".into()));
        }
    });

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
                error: name_error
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
                error: confirm_password_error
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

    let mut profile_server = ProfileServer {};

    profile_server.send(LoginEndpoint, InCreateUser { name: "".into() });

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
pub fn Auth() -> Element {
    let is_registering = use_signal(|| false);
    let mut notice = use_signal(String::new);

    rsx! {
        style {{
            concat!(
                include_str!(".././style.css"),
                include_str!(".././theme.css"),
            )
        }}
        main {
            class: "auth-background",
            section {
                class: "auth-card",
                Body {
                    Tabs {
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
