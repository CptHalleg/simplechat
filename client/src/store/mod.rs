use log::debug;
use log::info;
use reqwest::Client;
use reqwest::RequestBuilder;
use shared::concrete::auth_endpoints::AuthStore;
use shared::concrete::auth_endpoints::StoreFuture;
use shared::concrete::profile_endpoints::ProfileStore;
use shared::endpoint::CrudMethod;
use shared::endpoint::Endpoint;
use shared::endpoint::Store;
use shared::path::Path;
use shared::path::path_string;
use shared::payloads::PayloadIn;
use shared::payloads::PayloadOut;
use shared::route::Route;

pub struct ClientAuthStore {}

impl ClientAuthStore {
    pub fn new() -> Self {
        Self {}
    }
}

impl Store for ClientAuthStore {}
impl AuthStore for ClientAuthStore {
    fn register(&self, user_name: String) {}
    fn verify(&self, user_name: String) -> StoreFuture<bool> {
        Box::pin(async move { Ok(true) })
    }
}

pub struct AuthServer {
    reqwest_client: Client,
    store: ClientAuthStore,
}

impl AuthServer {
    pub fn new() -> Self {
        Self {
            store: ClientAuthStore::new(),
            reqwest_client: Client::new(),
        }
    }
}

impl AuthServer {
    pub async fn send<Rou, In, Out, Sto, End>(
        &mut self,
        _end: End,
        route: Rou,
        data: In,
    ) -> Result<Out, Box<dyn std::error::Error + Send + Sync>>
    where
        Rou: Route,
        In: PayloadIn,
        Out: PayloadOut,
        Sto: AuthStore + ?Sized + 'static,
        End: Endpoint<Input = In, Output = Out, Route = Rou, Store = Sto>,
    {
        let url = format!(
            "http://localhost:6969{}",
            path_string(route.get_path().get_path())
        );
        info!("sending request to {} {}", End::METHOD, url);
        let builder = match End::METHOD {
            CrudMethod::Create => self.reqwest_client.post(url),
            CrudMethod::Read => self.reqwest_client.get(url),
            CrudMethod::Update => self.reqwest_client.put(url),
            CrudMethod::Delete => self.reqwest_client.delete(url),
        };

        let response = builder.json(&data).send().await?.error_for_status()?;
        let body = response.bytes().await?;
        let response_body_text = body
            .iter()
            .flat_map(|byte| std::ascii::escape_default(*byte))
            .map(char::from)
            .collect::<String>();
        debug!("response body: {response_body_text}");

        let output = serde_json::from_slice::<Out>(&body)?;
        Ok(output)
    }
}
