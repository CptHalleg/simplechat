use crate::endpoint::CrudMethod;
use crate::endpoint::Endpoint;
use crate::endpoint::Store;
use crate::path::Path;
use crate::path::PathCapture;
use crate::path::PathConstant;
use crate::path::PathRoot;
use crate::path::PathSegment;
use crate::path::PatternSegmentInfo;
use crate::path::SegmentInfo;
use crate::payloads::*;
use crate::route::*;
use crate::types::User;
use crate::types::UserHandle;
use macros::PayloadIn;
use macros::path_capture;
use macros::path_constant;
use macros::route;
use serde::Deserialize;
use serde::Serialize;
use std::sync::Arc;
use std::{collections::HashMap, str::FromStr};
use std::{future::Future, pin::Pin};

pub type StoreFuture<T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send>>;

pub trait AuthStore: Store {
    fn register(&self, user_name: String);
    fn verify(&self, user_name: String) -> StoreFuture<bool>;
}

path_constant!(Auth : PathRoot);
path_constant!(Register : Auth);
path_constant!(Login: Auth);
route!(RegisterRoute : Register);
route!(LoginRoute : Login);

#[derive(PayloadIn, Serialize, Deserialize, Debug, Clone)]
pub struct RegisterIn {
    pub handle: UserHandle,
    pub password: String,
}

pub struct RegisterEndpoint;
impl Endpoint for RegisterEndpoint {
    const METHOD: CrudMethod = CrudMethod::Create;

    type Route = RegisterRoute;
    type Input = RegisterIn;
    type Output = NoPayload;
    type Store = dyn AuthStore;

    async fn handle(
        context: Arc<Self::Store>,
        route: Self::Route,
        payload: Self::Input,
    ) -> Result<Self::Output, String> {
        let user_name = payload.handle.user_name;
        if context.verify(user_name.clone()).await? {
            return Err("A user with that name already exists".into());
        }

        context.register(user_name);
        Ok(NoPayload)
    }
}

#[derive(PayloadIn, Serialize, Deserialize, Debug, Clone)]
pub struct LoginIn {
    pub name: String,
    pub password: String,
}

pub struct LoginEndpoint;
impl Endpoint for LoginEndpoint {
    const METHOD: CrudMethod = CrudMethod::Read;

    type Route = LoginRoute;
    type Input = LoginIn;
    type Output = NoPayload;
    type Store = dyn AuthStore;

    async fn handle(
        context: Arc<Self::Store>,
        route: Self::Route,
        payload: Self::Input,
    ) -> Result<Self::Output, String> {
        if context.verify(payload.name.clone()).await? {
            return Ok(NoPayload);
        }
        return Err("No user with that name exists".into());
    }
}
