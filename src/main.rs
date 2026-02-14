use iced::{
    exit,
    widget::{column, text},
    Element, Length, Task, Theme,
};
mod footer;
mod message;

use footer::footer;
use message::Message;

#[derive(Default)]
struct App {}

fn main() -> iced::Result {
    iced::application(App::default, update, view)
        .theme(theme)
        .run()
}

fn update(_app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::QuitButtonPressed => exit(),
    }
}

fn view(_app: &App) -> Element<'_, Message> {
    let text_message = text("Ciao").size(20);
    column![
        text_message,
        iced::widget::space::vertical().height(Length::Fill),
        footer()
    ]
    .into()
}

fn theme(_state: &App) -> Theme {
    Theme::CatppuccinMocha
}
