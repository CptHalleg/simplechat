use std::{fmt::format, path::StripPrefixError};

use crate::path::{Path, SegmentInfo, path_string, pattern_path_string};
use log::info;
use reqwest::Client;

use crate::{
    endpoints::{CrudMethod, Endpoint},
    payloads::{PayloadIn, PayloadOut},
    request::RequestError::{Invalid, NoConnection},
    route::Route,
};
use log::debug;
use log::error;

pub enum RequestError {
    NoConnection,
    Invalid,
}

pub async fn request<Rou, In, Out, End>(
    _end: End,
    client: Client,
    route: Rou,
    input: In,
) -> Result<Out, RequestError>
where
    Rou: Route,
    In: PayloadIn,
    Out: PayloadOut,
    End: Endpoint<Input = In, Output = Out, Route = Rou>,
{
    let path_string = path_string(route.get_path().get_path());
    let url = format!("http://localhost:3000{}", path_string);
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
