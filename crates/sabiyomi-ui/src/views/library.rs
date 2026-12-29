use crate::message::Message;
use iced::{
    Element,
    widget::{column, text},
};
use sabiyomi_core::models::manga::Manga;

pub fn view<'a>(library_manga: &'a [Manga]) -> Element<'a, Message> {
    column![
        text("Library").size(28),
        text(format!("Saved manga: {}", library_manga.len())),
    ]
    .spacing(12)
    .into()
}
