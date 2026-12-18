use crate::payloads::*;
use crate::route::*;
use std::fmt::Display;

pub enum CrudMethod {
    Create,
    Read,
    Update,
    Delete,
}
impl Display for CrudMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CrudMethod::Create => f.write_str("POST"),
            CrudMethod::Read => f.write_str("GET"),
            CrudMethod::Update => f.write_str("PUT"),
            CrudMethod::Delete => f.write_str("DELETE"),
        }
    }
}
pub trait Endpoint {
    const METHOD: CrudMethod;

    type Route: Route;
    type Input: PayloadIn;
    type Output: PayloadOut;
}

pub struct CreateUser;
impl Endpoint for CreateUser {
    const METHOD: CrudMethod = CrudMethod::Create;

    type Route = UsersRoute;
    type Input = InCreateUser;
    type Output = OutCreateUser;
}

pub struct Login;
impl Endpoint for Login {
    const METHOD: CrudMethod = CrudMethod::Read;

    type Route = UsersRoute;
    type Input = InCreateUser;
    type Output = OutCreateUser;
}


pub struct GetUser;
impl Endpoint for GetUser {
    const METHOD: CrudMethod = CrudMethod::Read;

    type Route = SpecificUserRoute;
    type Input = NoPayload;
    type Output = OutGetUser;
}

pub struct Test;
impl Endpoint for Test {
    const METHOD: CrudMethod = CrudMethod::Read;

    type Route = TestRoute;
    type Input = NoPayload;
    type Output = NoPayload;
}
