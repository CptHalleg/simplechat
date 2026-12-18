use crate::login::LoginState;
use crate::websocket::WebSocket;
use iced::Task;
use iced::widget::pane_grid::state;
use reqwest::Client;

pub enum LoadingAction {
    ToLogin(LoginState),
}

#[derive(Debug, Clone)]
pub enum LoadingMsg {
    WebSocketInitialized(WebSocket),
}

#[derive(Debug, Clone)]
pub struct LoadingState {
    pub websocket: Option<WebSocket>,
}

pub fn update(
    state: &mut LoadingState,
    message: LoadingMsg,
) -> (Task<LoadingMsg>, Option<LoadingAction>) {
    match message {
        LoadingMsg::WebSocketInitialized(websocket) => {
            state.websocket = Some(websocket);
            (Task::none(), check_state(state))
        }
    }
}

fn check_state(state: &LoadingState) -> Option<LoadingAction> {
    match state {
        LoadingState {
            websocket: Some(websocket),
        } => Some(LoadingAction::ToLogin(LoginState {
            client: Client::new(),
            websocket: websocket.clone(),
            status: Option::None,
            ip_input_value: String::from("127.0.0.1:6767"),
            name_input_value: String::new(),
            register_ip_input_value: String::from("127.0.0.1:6767"),
            register_name_input_value: String::new(),
        })),
        LoadingState { websocket: None } => None,
    }
}
