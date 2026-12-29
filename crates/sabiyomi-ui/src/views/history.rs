use crate::message::Message;
use iced::{
    Element,
    widget::{column, text},
};

pub fn view<'a>() -> Element<'a, Message> {
    column![
        text("Reading History").size(28),
        text("Recently read chapters will appear here."),
    ]
    .spacing(12)
    .into()
}
