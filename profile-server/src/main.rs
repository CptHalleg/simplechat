use log::info;
use server_shared::{database::db_pool, routes::RouteBuilder};
use shared::concrete::auth_endpoints::AuthStore;
use shared::concrete::auth_endpoints::LoginEndpoint;
use shared::concrete::auth_endpoints::RegisterEndpoint;
use shared::concrete::auth_endpoints::StoreFuture;
use shared::concrete::profile_endpoints::ProfileStore;
use shared::endpoint::*;
use sqlx::Pool;
use sqlx::Postgres;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool<Postgres>,
    pub me_url: String,
}

impl Store for AppState {}
impl AuthStore for AppState {
    fn register(&self, user_name: String) {
        let pool = self.pool.clone();

        tokio::spawn(async move {
            if let Err(error) = sqlx::query(
                "INSERT INTO users (user_name, display_name)
                 VALUES ($1, $2)",
            )
            .bind(&user_name)
            .bind(&user_name)
            .execute(&pool)
            .await
            {
                log::error!("Failed to create user: {error}");
            }
        });
    }

    fn verify(&self, user_name: String) -> StoreFuture<bool> {
        let pool = self.pool.clone();
        println!("name: {}", user_name);
        Box::pin(async move {
            sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (
                    SELECT 1 FROM users WHERE user_name = $1
                )",
            )
            .bind(user_name)
            .fetch_one(&pool)
            .await
            .map(|x| {
                println!("existed: {}", x);
                x
            })
            .map_err(|error| {
                log::error!("Failed to check whether user exists: {error}");
                error.to_string()
            })
            .clone()
        })
    }
}

#[tokio::main]
pub async fn main() {
    env_logger::init();
    info!("Logger initialized!");

    let pool = db_pool().await;
    let state = AppState {
        pool,
        me_url: "".into(),
    };
    let app = RouteBuilder::<dyn AuthStore>::new(Arc::new(state))
        .route(RegisterEndpoint)
        .route(LoginEndpoint)
        .build();

    let listener = tokio::net::TcpListener::bind("localhost:6969")
        .await
        .unwrap();

    info!("registered at port {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
