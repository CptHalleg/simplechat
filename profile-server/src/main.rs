use axum::{Router, routing::get};
use log::info;
use server_shared::{database::db_pool, routes::RouteBuilder};
use shared::{endpoints::*, route::SpecificUserRoute};
use warp::path;

use serde::de::IntoDeserializer;
use server_shared::routes::AppState;
use std::sync::Arc;
//use server_shared::{route, serve_and_run};

mod handlers;

#[tokio::main]
pub async fn main() {
    env_logger::init();
    info!("Logger initialized!");

    let pool = db_pool().await;
    let state = AppState {
        pool,
        me_url: "".into(),
    };
    let app = RouteBuilder::<dyn ProfileStore>::new(Arc::new(state))
        .route(GetUser)
        .route(CreateUser)
        .route(Test)
        .build();

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    info!("registered at port {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
