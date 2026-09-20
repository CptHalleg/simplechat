use crate::route::{Route, Users};
use macros::params;
use serde::{Deserialize, de::DeserializeOwned};
use std::fmt::Debug;

use crate::route::RouteCapture;
use crate::route::RouteConstant;
use crate::route::{EndRoute, UserId};

pub trait Parameters<R>: DeserializeOwned + Send + Debug + 'static
where
    R: Route,
{
    fn get_route_string() -> String;
}

#[derive(Deserialize, Clone, Debug)]
#[params(Users)]
#[params()]
pub struct NoParams;

#[derive(Deserialize, Clone, Debug)]
#[params(Users, {UserId})]
pub struct GetUserParams;
