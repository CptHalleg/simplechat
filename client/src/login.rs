use std::sync::Arc;

use iced::Task;
use reqwest::Client;
use shared::endpoints::CreateUser;
use shared::path::PathCapture;
use shared::path::PathConstant;
use shared::path::PathRoot;
use shared::path::Users;
use shared::payloads::InCreateUser;
use shared::request::RequestError;
use shared::request::request;
use shared::route::Route;
use shared::route::UsersRoute;
use shared::types::UserHandle;

use crate::core::CoreState;
use crate::login::LoginMsg::Error;
use crate::login::LoginMsg::RegisterSuccess;
use crate::login::StatusDisplay::Info;
use crate::websocket::Instruction::Connect;
use crate::websocket::WebSocket;
use shared::payloads::OutCreateUser;

pub enum LoginAction {
    ToCore(CoreState),
}

#[derive(Debug, Clone)]
pub enum LoginMsg {
    ChangedNameInput(String),
    ChangedIpInput(String),
    ChangedRegisterNameInput(String),
    ChangedRegisterIpInput(String),
    ConnectClicked,
    RegisterClicked,
    RegisterSuccess(OutCreateUser),
    WebsocketConnected,
    LoginSuccess,
    Error(String),
}

#[derive(Debug, Clone)]
pub enum StatusDisplay {
    Info(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub struct LoginState {
    pub client: Client,
    pub websocket: WebSocket,
    pub status: Option<StatusDisplay>,
    pub name_input_value: String,
    pub ip_input_value: String,
    pub register_name_input_value: String,
    pub register_ip_input_value: String,
}

pub fn update(state: &mut LoginState, message: LoginMsg) -> (Task<LoginMsg>, Option<LoginAction>) {
    match message {
        LoginMsg::ChangedNameInput(s) => {
            state.name_input_value = s;
            (Task::none(), None)
        }
        LoginMsg::ChangedIpInput(s) => {
            state.ip_input_value = s;
            (Task::none(), None)
        }
        LoginMsg::ChangedRegisterNameInput(s) => {
            state.register_name_input_value = s;
            (Task::none(), None)
        }
        LoginMsg::ChangedRegisterIpInput(s) => {
            state.register_ip_input_value = s;
            (Task::none(), None)
        }
        LoginMsg::ConnectClicked => {
            let mut websocket = state.websocket.clone();
            let address = state.ip_input_value.clone();

            (
                Task::future(async move {
                    websocket.send(Connect(address)).await;
                })
                .discard(),
                None,
            )
        }
        LoginMsg::WebsocketConnected => (Task::none(), None),
        LoginMsg::LoginSuccess => todo!(),
        LoginMsg::RegisterClicked => {
            let input = InCreateUser {
                name: state.register_name_input_value.clone(),
            };
            let new_client = state.client.clone();
            (
                Task::future(async move { todo!() }).map(
                    |result: Result<OutCreateUser, RequestError>| match result {
                        Ok(user) => RegisterSuccess(user),
                        Err(_) => Error(String::from("failed to create user")),
                    },
                ),
                None,
            )
        }
        LoginMsg::RegisterSuccess(user) => {
            state.status = Some(Info(String::from("User was successfully created")));
            state.name_input_value = user.user.handle.user_name;
            (Task::none(), None)
        }
        LoginMsg::Error(e) => {
            state.status = Some(StatusDisplay::Error(e));
            (Task::none(), None)
        }
    }
}
