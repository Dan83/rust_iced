use iced::widget::{button, button::Status, row, text};
use iced::{Background, Border, Color, Element, Padding, Shadow, Theme, Vector};

use crate::message::Message;

fn style_button(theme: &Theme, _status: Status) -> button::Style {
    let palette = theme.extended_palette();
    let base_color = palette.primary.base.color;
    let text_color = palette.primary.base.text;

    button::Style {
        background: Some(Background::Color(base_color)),
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            radius: iced::border::Radius {
                top_left: 8.0,
                top_right: 8.0,
                bottom_right: 8.0,
                bottom_left: 8.0,
            },

            ..Default::default()
        },
        shadow: Shadow {
            color: Color::BLACK,
            offset: Vector::new(0.0, 2.0),
            blur_radius: 4.0,
        },
        ..Default::default()
    }
}

pub fn footer() -> Element<'static, Message> {
    row![
        iced::widget::space::horizontal(),
        button(text("Close").size(10))
            .padding(10)
            .on_press(Message::QuitButtonPressed)
            .style(style_button)
    ]
    .padding(Padding {
        top: 0.0,
        bottom: 5.0,
        left: 0.0,
        right: 5.0,
    })
    .into()
}
