use crate::pages::auth::Auth;
use dioxus_desktop::{Config, WindowBuilder};

mod components;
mod pages;
mod store;

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(Config::new().with_window(WindowBuilder::new().with_decorations(false)))
        .launch(Auth);
}
