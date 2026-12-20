use crate::components::Tabs;
use crate::components::button::PrimaryButton;
use crate::components::container::Body;
use crate::components::text_field::{Autocomplete, InputType, TextField};
use crate::store::AuthServer;
use dioxus::prelude::*;
use shared::concrete::auth_endpoints::Auth;
use shared::concrete::auth_endpoints::Login;
use shared::concrete::auth_endpoints::LoginEndpoint;
use shared::concrete::auth_endpoints::LoginIn;
use shared::concrete::auth_endpoints::LoginRoute;
use shared::concrete::auth_endpoints::Register;
use shared::concrete::auth_endpoints::RegisterEndpoint;
use shared::concrete::auth_endpoints::RegisterIn;
use shared::concrete::auth_endpoints::RegisterRoute;
use shared::path::PathConstant;
use shared::path::PathRoot;
use shared::route::Route;
use shared::types::UserHandle;

#[component]
fn RegisterPanel() -> Element {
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
                    spawn(async move {
                        let mut auth_server = AuthServer::new();
                        let route = RegisterRoute::new(Register::new(Auth::new(PathRoot)));

                        let data =
                            RegisterIn {
                                handle:
                                    UserHandle{
                                        server: server.read().as_str().into(),
                                        user_name: name.read().as_str().into()
                                    },
                                password: password.read().as_str().into()
                            };

                        match auth_server
                            .send(RegisterEndpoint, route, data)
                            .await
                        {
                            Ok(response) => println!("Register response: {response:?}"),
                            Err(error) => println!("Register request failed: {error}"),
                        }
                    });
                }
            }
        }
    }
}

#[component]
fn LoginPanel() -> Element {
    let server = use_signal(|| String::from("localhost"));
    let name = use_signal(String::new);
    let password = use_signal(String::new);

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
                autocomplete: Autocomplete::CurrentPassword,
                current_value: password,
            }
            PrimaryButton {
                label: "Sign in",
                onclick: move |_| {
                    spawn(async move {
                        let mut auth_server = AuthServer::new();
                        let route = LoginRoute::new(Login::new(Auth::new(PathRoot)));

                        let data =
                            LoginIn {
                                name: name.read().as_str().into(),
                                password: password.read().as_str().into()
                            };

                        match auth_server
                            .send(LoginEndpoint, route, data)
                            .await
                        {
                            Ok(response) => println!("Login response: {response:?}"),
                            Err(error) => println!("Login request failed: {error}"),
                        }
                    });
                },
            }
        }
    }
}

#[component]
pub fn AuthPanel() -> Element {
    let is_registering = use_signal(|| false);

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
                        RegisterPanel {}
                    } else {
                        LoginPanel {}
                    }
                }
            }
        }
    }
}
