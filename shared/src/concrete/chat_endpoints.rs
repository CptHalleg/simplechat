use crate::endpoint::CrudMethod;
use crate::endpoint::Endpoint;
use crate::endpoint::Store;
use crate::path::Path;
use crate::path::PathConstant;
use crate::path::PathRoot;
use crate::path::PathSegment;
use crate::path::PatternSegmentInfo;
use crate::path::SegmentInfo;
use crate::payloads::*;
use crate::route::*;
use macros::path_constant;
use macros::route;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;

pub trait ChatStore: Store {}
path_constant!(Messages : PathRoot);
route!(MessagesRoute : Messages);

pub struct SendMessageEndpoint;
impl Endpoint for SendMessageEndpoint {
    const METHOD: CrudMethod = CrudMethod::Create;

    type Route = MessagesRoute;
    type Input = NoPayload;
    type Output = NoPayload;
    type Store = dyn ChatStore;

    async fn handle(
        context: Arc<Self::Store>,
        route: Self::Route,
        payload: Self::Input,
    ) -> Result<Self::Output, String> {
        todo!()
    }
}
