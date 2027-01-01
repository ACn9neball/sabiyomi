use crate::{
    app::CoverState,
    message::Message,
    views::{COVER_HEIGHT, COVER_WIDTH},
};
use iced::{
    Background, Border, Element, Length, Theme,
    widget::{Space, button, column, container, image, row, scrollable, text},
};
use sabiyomi_core::models::{chapter::Chapter, manga::Manga};

pub fn view<'a>(
    manga: Option<&'a Manga>,
    chapters: &'a [Chapter],
    current_cover: &'a Option<CoverState>,
) -> Element<'a, Message> {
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

fn left<'a>(current_cover: &'a Option<CoverState>, manga: &'a Manga) -> Element<'a, Message> {
    let mini_info: Element<'a, Message> = column![
        text(&manga.name)
            .size(16)
            .wrapping(text::Wrapping::WordOrGlyph),
        text(manga.author.as_deref().unwrap_or("Unknown"))
            .size(13)
            .wrapping(text::Wrapping::WordOrGlyph),
    ]
    .spacing(6)
    .width(Length::Fill)
    .into();

    column![
        row![detail_cover(current_cover), mini_info]
            .spacing(12)
            .align_y(iced::Alignment::Start),
        // good spot later for a "Start Reading" / "Add to Library" button
    ]
    .spacing(12)
    .width(Length::Fixed(340.0))
    .into()
}

fn right<'a>(chapters: &'a [Chapter]) -> Element<'a, Message> {
    let rows = chapters.iter().map(|item| {
        let content = column![text(&item.name).size(16),].spacing(4);

        button(content).width(Length::Fill).padding(12).into()
    });

    scrollable(column(rows).spacing(8).padding(10).width(Length::Fill))
        .height(Length::Fill)
        .into()
}

fn detail_cover<'a>(current_cover: &'a Option<CoverState>) -> Element<'a, Message> {
    let cover_widget: Element<'a, Message> = match current_cover {
        Some(CoverState::Loaded(handle)) => image(handle.clone())
            .width(Length::Fixed(COVER_WIDTH))
            .height(Length::Fixed(COVER_HEIGHT))
            .content_fit(iced::ContentFit::Cover)
            .into(),
        Some(CoverState::Loading) => container(text("Loading...").size(12))
            .width(Length::Fixed(COVER_WIDTH))
            .height(Length::Fixed(COVER_HEIGHT))
            .center_x(Length::Fixed(COVER_WIDTH))
            .center_y(Length::Fixed(COVER_HEIGHT))
            .into(),
        _ => container(text("No Cover").size(12))
            .width(Length::Fixed(COVER_WIDTH))
            .height(Length::Fixed(COVER_HEIGHT))
            .center_x(Length::Fixed(COVER_WIDTH))
            .center_y(Length::Fixed(COVER_HEIGHT))
            .into(),
    };

    container(cover_widget).padding(0).into()
}
