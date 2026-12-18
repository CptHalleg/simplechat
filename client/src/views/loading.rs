use crate::app::AppMsg;
use crate::loading::LoadingState;
use iced::Element;
use iced::Length;
use iced::widget::column;
use iced::widget::container;
use iced::widget::text;

pub fn view(_state: &LoadingState) -> Element<'_, AppMsg> {
    return container(column([
        text("SimpleChat").size(30).into(),
        text("loading...").size(24).into(),
    ]))
    .center(Length::Fill)
    .into();
}
