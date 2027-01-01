use crate::message::Message;
use iced::{
    Background, Border, Element, Length, Theme,
    widget::{Space, container},
};
use sabiyomi_core::models::manga::Manga;

pub fn view<'a>(library_manga: &'a [Manga]) -> Element<'a, Message> {
    container(Space::new().width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(palette.background.weak.color)),
                border: Border {
                    color: palette.background.strong.color,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}
