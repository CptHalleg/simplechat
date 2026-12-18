use axum::{Router, routing::get};
use log::info;
use server_shared::{database::db_pool, routes::RouteBuilder};
use shared::{endpoints::*, route::SpecificUserRoute};
use warp::path;

use crate::handlers::{create_user, get_test, get_user};
//use server_shared::{route, serve_and_run};

mod handlers;

#[tokio::main]
pub async fn main() {
    env_logger::init();
    info!("Logger initialized!");

    let pool = db_pool().await;
    let app = RouteBuilder::new(pool, String::new())
        .route(GetUser, get_user)
        .route(CreateUser, create_user)
        .route(Test, get_test)
        .build();

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    info!("registered at port {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
