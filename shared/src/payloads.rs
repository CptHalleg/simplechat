use macros::PayloadIn;
use macros::PayloadOut;
use serde::Deserialize;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Debug;

pub trait PayloadIn: Serialize + DeserializeOwned + Debug + Clone + Send + 'static {}
pub trait PayloadOut: Serialize + DeserializeOwned + Debug + Clone + Send + 'static {}

#[derive(PayloadIn, PayloadOut, Serialize, Deserialize, Debug, Clone)]
pub struct NoPayload;
