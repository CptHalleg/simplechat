pub struct Register;

use crate::endpoint::CrudMethod;
use crate::endpoint::Endpoint;
use crate::endpoint::ProfileStore;
use crate::path::Path;
use crate::path::PathCapture;
use crate::path::PathConstant;
use crate::path::PathRoot;
use crate::path::PathSegment;
use crate::path::PatternSegmentInfo;
use crate::path::SegmentInfo;
use crate::payloads::*;
use crate::route::*;
use macros::path_capture;
use macros::path_constant;
use macros::route;
use serde::Deserialize;
use serde::Serialize;
use std::sync::Arc;
use std::{collections::HashMap, str::FromStr};

path_constant!(Users : PathRoot);
path_capture!(UserId<u64> : Users);

route!(UsersRoute : Users);

pub struct SpecificUserRoute {
    path: UserId,
}
impl Route for SpecificUserRoute {
    type Path = UserId;
    fn new(path: Self::Path) -> Self {
        Self { path }
    }
    fn get_path(&self) -> &Self::Path {
        &self.path
    }
}

pub struct RootRoute {
    path: PathRoot,
}
impl Route for RootRoute {
    type Path = PathRoot;
    fn new(path: Self::Path) -> Self {
        Self { path }
    }
    fn get_path(&self) -> &Self::Path {
        &self.path
    }
}

impl Endpoint for Register {
    const METHOD: CrudMethod = CrudMethod::Create;

    type Route = UsersRoute;
    type Input = InCreateUser;
    type Output = OutCreateUser;
    type Store = dyn ProfileStore;

    async fn handle(
        context: Arc<Self::Store>,
        route: Self::Route,
        payload: Self::Input,
    ) -> Result<Self::Output, String> {
        todo!()
    }
}

pub struct Login;
impl Endpoint for Login {
    const METHOD: CrudMethod = CrudMethod::Read;

    type Route = UsersRoute;
    type Input = InCreateUser;
    type Output = OutCreateUser;
    type Store = dyn ProfileStore;

    async fn handle(
        context: Arc<Self::Store>,
        route: Self::Route,
        payload: Self::Input,
    ) -> Result<Self::Output, String> {
        todo!()
    }
}
