use std::collections::HashMap;

use crate::{
    app::CoverState,
    message::Message,
    views::{CARD_HEIGHT, CARD_WIDTH, COVER_HEIGHT, COVER_WIDTH, FOOTER_HEIGHT, GRID_SPACING},
};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Theme,
    widget::{button, column, container, image, row, scrollable, stack, text},
};
use sabiyomi_core::models::manga::{Manga, status_str};

pub fn view<'a>(
    library_manga: &'a [Manga],
    usable_width: f32,
    local_covers: &'a HashMap<String, CoverState>,
) -> Element<'a, Message> {
    let columns = calc_columns(usable_width, CARD_WIDTH, GRID_SPACING);
    let rows = library_manga.chunks(columns).map(|chunk| {
        let mut r = row![].spacing(GRID_SPACING);
        for manga in chunk {
            r = r.push(manga_card(manga, local_covers));
        }

        for _ in chunk.len()..columns {
            r = r.push(container(text("")).width(Length::Fixed(CARD_WIDTH)));
        }
        r.into()
    });

    let content: Element<'a, Message> =
        scrollable(container(column(rows).spacing(14)).padding(iced::Padding {
            top: 0.0,
            right: 18.0,
            bottom: 0.0,
            left: 0.0,
        }))
        .height(Length::Fill)
        .into();

    let main: Element<'a, Message> = column![content,].spacing(16).padding(20).into();

    row![main].into()
}

fn calc_columns(available_width: f32, card_width: f32, spacing: f32) -> usize {
    let main_padding_x: f32 = 40.0;
    let scrollbar_gutter: f32 = 16.0;
    let aw = available_width - main_padding_x - scrollbar_gutter;
    if aw <= card_width {
        return 1;
    }

    let cols = ((aw + spacing) / (card_width + spacing)).floor() as usize;
    cols.max(1)
}

pub fn manga_card<'a>(
    manga: &'a Manga,
    covers: &'a HashMap<String, CoverState>,
) -> Element<'a, Message> {
    let cover_image: Element<'a, Message> =
        match manga.image_url.as_ref().and_then(|u| covers.get(u)) {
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

    let status_badge = container(
        container(text(status_str(manga.status.clone())).size(10))
            .padding([3, 8])
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.08, 0.08, 0.1, 0.85))),
                text_color: Some(Color::WHITE),
                border: Border {
                    radius: 10.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
    )
    .width(Length::Fixed(COVER_WIDTH))
    .height(Length::Fixed(COVER_HEIGHT))
    .align_x(Alignment::Start)
    .align_y(Alignment::End)
    .padding(8);

    let cover_with_badge = container(stack![cover_image, status_badge])
        .width(Length::Fixed(COVER_WIDTH))
        .height(Length::Fixed(COVER_HEIGHT))
        .clip(true);

    let footer = container(
        column![text(&manga.name).size(13).wrapping(text::Wrapping::Glyph),]
            .spacing(2)
            .width(Length::Fill),
    )
    .width(Length::Fixed(CARD_WIDTH))
    .height(Length::Fixed(FOOTER_HEIGHT))
    .padding([8, 10])
    .clip(true);

    let card_frame = container(
        column![
            container(cover_with_badge)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(Padding {
                    top: 9.0,
                    bottom: 0.0,
                    right: 9.0,
                    left: 9.0
                }),
            footer
        ]
        .spacing(0),
    )
    .width(Length::Fixed(CARD_WIDTH))
    .height(Length::Fixed(CARD_HEIGHT))
    .align_x(Alignment::Center)
    .clip(true);

    button(card_frame)
        .padding(0)
        .width(Length::Fixed(CARD_WIDTH))
        .height(Length::Fixed(CARD_HEIGHT))
        //  .on_press(Message::MangaSelected(manga.clone()))
        .style(|theme: &Theme, status| {
            let p = theme.extended_palette();
            let (bg, border_color) = match status {
                button::Status::Hovered => (p.background.strong.color, p.primary.base.color),
                button::Status::Pressed => (p.background.strong.color, p.primary.strong.color),
                _ => (p.background.weak.color, p.background.strong.color),
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: p.background.base.text,
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}
