use crate::app::AppMsg;
use crate::login::LoginMsg;
use crate::login::LoginState;
use crate::login::StatusDisplay;
use iced::Element;
use iced::Length;
use iced::widget::Space;
use iced::widget::button;
use iced::widget::column;
use iced::widget::container;
use iced::widget::text;
use iced::widget::text_input;

pub fn view(state: &LoginState) -> Element<'_, AppMsg> {
    let name_input: Element<AppMsg> = text_input("Name: ", &state.name_input_value)
        .on_input(|x| AppMsg::Login(LoginMsg::ChangedNameInput(x)))
        .into();

    let ip_input: Element<AppMsg> = text_input("ip: ", &state.ip_input_value)
        .on_input(|x| AppMsg::Login(LoginMsg::ChangedIpInput(x)))
        .into();

    let confirm_button: Element<AppMsg> = button("Connect")
        .on_press(AppMsg::Login(LoginMsg::ConnectClicked))
        .into();

    let register_name_input: Element<AppMsg> =
        text_input("Name: ", &state.register_name_input_value)
            .on_input(|x| AppMsg::Login(LoginMsg::ChangedRegisterNameInput(x)))
            .into();

    let register_ip_input: Element<AppMsg> = text_input("ip: ", &state.register_ip_input_value)
        .on_input(|x| AppMsg::Login(LoginMsg::ChangedRegisterIpInput(x)))
        .into();

    let register_button: Element<AppMsg> = button("Register")
        .on_press(AppMsg::Login(LoginMsg::RegisterClicked))
        .into();

    let error_display: Element<AppMsg> = match &state.status {
        Option::Some(StatusDisplay::Info(s)) => text(s).into(),
        Option::Some(StatusDisplay::Error(s)) => text(s).into(),
        Option::None => Space::new()
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into(),
    };

    return container(column([
        text("SimpleChat").size(30).into(),
        error_display,
        text("login").size(24).into(),
        ip_input,
        name_input,
        confirm_button,
        text("register").size(24).into(),
        register_ip_input,
        register_name_input,
        register_button,
    ]))
    .center(Length::Fill)
    .into();
}
