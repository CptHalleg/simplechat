use log::info;
use server_shared::routes::AppState;
use server_shared::{database::db_pool, routes::RouteBuilder};
use shared::{concrete::profile_endpoints::*, endpoint::*};
use std::sync::Arc;
//use server_shared::{route, serve_and_run};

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
        .route(RegisterEndpoint)
        .build();

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    info!("registered at port {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
