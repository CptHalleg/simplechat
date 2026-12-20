use crate::pages::auth::AuthPanel;
use dioxus_desktop::{Config, WindowBuilder};
use log::info;

mod components;
mod pages;
mod store;

fn main() {
    env_logger::init();
    info!("Logger initialized!");

    dioxus::LaunchBuilder::new()
        .with_cfg(Config::new().with_window(WindowBuilder::new().with_decorations(false)))
        .launch(AuthPanel);
}
