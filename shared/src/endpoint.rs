use crate::payloads::*;
use crate::route::*;
use std::fmt::Display;
use std::sync::Arc;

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

pub trait ListStore<I, T> {
    fn get_all(&mut self) -> Vec<T>;
    fn get_one(&mut self, id: I) -> Option<T>;
    fn add(&mut self, value: T) -> bool;
    fn remove(&mut self, id: I) -> bool;
    fn update(&mut self, id: I, value: T) -> bool;
}

pub trait Store: Sync + Send {}
pub trait ProfileStore: Store {
    fn createUser(&self);
}
pub trait ChatStore: Store {}

pub trait Endpoint {
    const METHOD: CrudMethod;

    type Route: Route;
    type Input: PayloadIn;
    type Output: PayloadOut;
    type Store: Store + ?Sized;

    fn handle(
        store: Arc<Self::Store>,
        route: Self::Route,
        payload: Self::Input,
    ) -> impl Future<Output = Result<Self::Output, String>> + Send;
}
