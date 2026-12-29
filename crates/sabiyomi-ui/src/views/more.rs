use crate::message::Message;
use iced::{
    Element,
    widget::{column, text},
};

pub fn view<'a>() -> Element<'a, Message> {
    column![text("More").size(28), text("More settings."),]
        .spacing(12)
        .into()
}
