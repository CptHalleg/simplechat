use std::collections::HashMap;

use axum::Json;
use axum::Router;
use axum::extract::Path;
use axum::extract::State;
use axum::routing::MethodRouter;
use axum::routing::delete;
use axum::routing::get;
use axum::routing::post;
use axum::routing::put;
use log::info;
use shared::endpoint::CrudMethod;
use shared::endpoint::Endpoint;
use shared::endpoint::ProfileStore;
use shared::endpoint::Store;
use shared::path::Path as MyPath;
use shared::path::pattern_path_string;
use shared::payloads::PayloadIn;
use shared::payloads::PayloadOut;
use shared::route::Route;
use sqlx::{Pool, Postgres};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool<Postgres>,
    pub me_url: String,
}

impl Store for AppState {}
impl ProfileStore for AppState {
    fn createUser(&self) {
        todo!()
    }
}

pub struct RouteBuilder<S>
where
    S: Store + ?Sized,
{
    router: Router<()>,
    state: Arc<S>,
}

impl<S> RouteBuilder<S>
where
    S: Store + ?Sized + 'static,
{
    pub fn new(store: Arc<S>) -> Self {
        Self {
            router: Router::new(),
            state: store,
        }
    }

    pub fn build(self) -> Router<()> {
        self.router
    }

    pub fn route<Rou, In, Out, End>(self, _end: End) -> Self
    where
        Rou: Route,
        In: PayloadIn,
        Out: PayloadOut,
        End: Endpoint<Input = In, Output = Out, Route = Rou, Store = S>,
    {
        let path_string = pattern_path_string(Rou::Path::get_path_pattern());
        info!("registering {} {}", End::METHOD, path_string);

        let new_path_string = path_string.clone();
        let handler = async move |State(state): State<Arc<S>>,
                                  Path(map): Path<HashMap<String, String>>,
                                  Json(json): Json<In>|
                    -> Result<Json<Out>, String> {
            info!(
                "recieved request at {} {} params: {:#?}",
                End::METHOD,
                new_path_string,
                map
            );
            let path = Rou::Path::construct(&mut map.clone()).unwrap();
            let route = Rou::new(path);
            End::handle(state, route, json).await.map(|x| Json(x))
        };
        let method_function: MethodRouter<Arc<S>> = match End::METHOD {
            CrudMethod::Create => post(handler),
            CrudMethod::Read => get(handler),
            CrudMethod::Update => put(handler),
            CrudMethod::Delete => delete(handler),
        };

        let x = self.router.route(
            &path_string.clone(),
            method_function.with_state(self.state.clone()),
        );

        Self {
            router: x,
            state: self.state,
        }
    }
}
