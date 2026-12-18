use std::sync::Arc;

use iced::Element;
use iced::Font;
use iced::Length;
use iced::Task;
use iced::font::Weight;
use iced::widget::column;
use iced::widget::mouse_area;
use iced::widget::row;
use iced::widget::scrollable;
use iced::widget::text;
use iced::widget::text_input;
use shared::types::ClientToServerFrame;

use crate::app::AppMsg;
use crate::websocket::Instruction;
use crate::websocket::WebSocket;
use shared::types::ChatMessage;
use shared::types::Room;
use shared::types::User;

#[derive(Debug, Clone)]
pub enum CoreMsg {
    ChangedMessageInput(String),
    SendMessage(),
    RecievedMessage(ChatMessage),
    SelectConversation(usize),
}

#[derive(Debug, Clone)]
pub struct CoreState {
    pub websocket: WebSocket,
    pub user: Arc<User>,
    pub conversations: Vec<Room>,
    pub current_converstaion: usize,
}

pub fn update(state: &mut CoreState, message: CoreMsg) -> Task<AppMsg> {
    match message {
        CoreMsg::ChangedMessageInput(message) => {
            match state.conversations.get_mut(state.current_converstaion) {
                Option::Some(c) => {
                    c.input_text = message;
                }
                Option::None => (),
            }
            Task::none()
        }
        CoreMsg::RecievedMessage(message) => {
            match state.conversations.get_mut(state.current_converstaion) {
                Option::Some(c) => {
                    c.messages.push(message);
                    Task::none()
                }
                Option::None => Task::none(),
            }
        }
        CoreMsg::SendMessage() => match state.conversations.get_mut(state.current_converstaion) {
            Option::Some(c) => {
                let new_message = ChatMessage {
                    content: c.input_text.clone(),
                    author: state.user.handle.clone(),
                };
                c.messages.push(new_message.clone());
                c.input_text.clear();

                let mut websocket_clone = state.websocket.clone();
                let new_message_clone = new_message.clone();
                Task::future(async move {
                    websocket_clone
                        .send(Instruction::SendMessage(ClientToServerFrame::SendMessage(
                            new_message_clone,
                        )))
                        .await;
                })
                .discard()
            }
            Option::None => Task::none(),
        },
        CoreMsg::SelectConversation(i) => {
            state.current_converstaion = i;
            Task::none()
        }
    }
}
