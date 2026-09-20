use log::info;
use reqwest::Client;
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    endpoints::{CrudMethod, Endpoint},
    parameters::Parameters,
    payloads::{PayloadIn, PayloadOut},
    request::Error::{Invalid, NoConnection},
    route::Route,
};
use log::debug;
use log::error;

pub enum Error {
    NoConnection,
    Invalid,
}

pub async fn request<Rout, Params, In, Out, End>(
    _end: End,
    client: Client,
    input: In,
) -> Result<Out, Error>
where
    Rout: Route,
    Params: Parameters<Rout>,
    In: PayloadIn,
    Out: PayloadOut,
    End: Endpoint<Input = In, Output = Out, Parameters = Params, Route = Rout>,
{
    let url = format!("http://localhost:3000{}", Params::get_route_string());
    info!("sending request to {} {}...", End::METHOD, url.clone());
    debug!("url: {}", url);
    debug!("content: {:#?}", input);
    let method_function = match End::METHOD {
        CrudMethod::Create => Client::post,
        CrudMethod::Read => Client::get,
        CrudMethod::Update => Client::put,
        CrudMethod::Delete => Client::delete,
    };
    let response = method_function(&client, url.clone())
        .json(&input)
        .send()
        .await;

    info!("{} {} response: {:#?}", End::METHOD, url.clone(), response);
    match response {
        Ok(val) => match val.json::<Out>().await {
            Ok(val) => {
                debug!("content: {:#?}", val);
                Ok(val)
            }
            Err(err) => {
                error!("failed to decode message: {}", err);
                Err(Invalid)
            }
        },
        Err(err) => match err.is_timeout() {
            true => {
                error!("connection timeout");
                Err(NoConnection)
            }
            false => {
                error!("error: {}", err);
                Err(Invalid)
            }
        },
    }
}
