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
use log::debug;
use log::info;
use shared::endpoints::CrudMethod;
use shared::endpoints::Endpoint;
use shared::path::Path as MyPath;
use shared::path::pattern_path_string;
use shared::payloads::PayloadIn;
use shared::payloads::PayloadOut;
use shared::route::Route;
use sqlx::{Pool, Postgres};

#[derive(Clone)]
pub struct Context {
    pub pool: Pool<Postgres>,
    pub me_url: String,
}

pub struct RouteBuilder {
    router: Router<()>,

    context: Context,
}

impl RouteBuilder {
    pub fn new(pool: Pool<Postgres>, me_url: String) -> Self {
        Self {
            router: Router::new(),
            context: Context { pool, me_url },
        }
    }

    pub fn build(self) -> Router<()> {
        self.router
    }

    pub fn route<Rou, In, Out, End, Han, Fut>(self, _end: End, handler: Han) -> Self
    where
        Rou: Route,
        In: PayloadIn,
        Out: PayloadOut,
        End: Endpoint<Input = In, Output = Out, Route = Rou>,
        Han: Fn(Context, Rou::Path, In) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Result<Out, String>> + Send + 'static,
    {
        let path_string = pattern_path_string(Rou::Path::get_path_pattern());
        info!("registering {} {}", End::METHOD, path_string);

        let new_path_string = path_string.clone();
        let handler = async move |State(state): State<Context>,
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
            handler(state, path, json).await.map(|x| Json(x))
        };
        let method_function: MethodRouter<Context> = match End::METHOD {
            CrudMethod::Create => post(handler),
            CrudMethod::Read => get(handler),
            CrudMethod::Update => put(handler),
            CrudMethod::Delete => delete(handler),
        };

        let x = self.router.route(
            &path_string.clone(),
            method_function.with_state(self.context.clone()),
        );

        RouteBuilder {
            router: x,
            context: self.context,
        }
    }
}
