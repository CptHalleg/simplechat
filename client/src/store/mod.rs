use shared::endpoint::Endpoint;
use shared::endpoint::ProfileStore;
use shared::endpoint::Store;
use shared::payloads::PayloadIn;
use shared::payloads::PayloadOut;
use shared::route::Route;

pub struct ClientProfileStore {}

impl Store for ClientProfileStore {}
impl ProfileStore for ClientProfileStore {
    fn createUser(&self) {
        todo!()
    }
}

pub struct ProfileServer {}

impl ProfileServer {
    pub fn send<Rou, In, Out, Sto, End>(&mut self, _end: End, data: In)
    where
        Rou: Route,
        In: PayloadIn,
        Out: PayloadOut,
        Sto: ProfileStore + ?Sized + 'static,
        End: Endpoint<Input = In, Output = Out, Route = Rou, Store = Sto>,
    {
    }
}
