use log::debug;
use log::info;

mod app;
mod core;
mod loading;
mod login;
mod views;
mod websocket;

fn main() {
    env_logger::init();
    info!("Logger initialized!");
    app::run();
    debug!("exiting app");
}
