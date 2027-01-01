use crate::{
    app::CoverState,
    message::Message,
    views::{COVER_HEIGHT, COVER_WIDTH},
};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Theme,
    widget::{
        button, column, container, image, row, scrollable, space, stack, svg, text, text_input,
    },
};
use sabiyomi_core::models::{
    chapter::Chapter,
    manga::{Manga, status_str},
};
use std::collections::HashMap;

const FOOTER_HEIGHT: f32 = 44.0;
const CARD_HEIGHT: f32 = COVER_HEIGHT + FOOTER_HEIGHT + 9.0;
const CARD_WIDTH: f32 = COVER_WIDTH + 18.0;
const GRID_SPACING: f32 = 14.0;
const BOOK_SVG: &[u8] = include_bytes!("../../../../assets/book-open.svg");
const DETAILS: f32 = 340.0;

pub fn view<'a>(
    search_query: &'a str,
    manga_result: &'a [Manga],
    page_number: usize,
    has_next_page: bool,
    is_loading: bool,
    covers: &'a HashMap<String, CoverState>,
    usable_width: f32,
    selected_manga: Option<&'a Manga>,
    selected_chapters: &'a [Chapter],
    details_loading: bool,
) -> Element<'a, Message> {
    let columns = calc_columns(usable_width, CARD_WIDTH, GRID_SPACING);
    let top_bar = search_bar(search_query, "Search manga...");

    let content: Element<'a, Message> = if is_loading {
        text("Searching...").into()
    } else if manga_result.is_empty() {
        text("No manga found.").into()
    } else {
        let rows = manga_result.chunks(columns).map(|chunk| {
            let mut r = row![].spacing(GRID_SPACING);
            for manga in chunk {
                r = r.push(manga_card(manga, covers));
            }

            for _ in chunk.len()..columns {
                r = r.push(container(text("")).width(Length::Fixed(CARD_WIDTH)));
            }
            r.into()
        });

        scrollable(container(column(rows).spacing(14)).padding(iced::Padding {
            top: 0.0,
            right: 18.0,
            bottom: 0.0,
            left: 0.0,
        }))
        .height(Length::Fill)
        .into()
    };

    let main: Element<'a, Message> = column![
        top_bar,
        content,
        pagination(page_number, is_loading, has_next_page)
    ]
    .spacing(16)
    .padding(20)
    .into();

    let right_panel: Element<'a, Message> = match selected_manga {
        Some(manga) => details(manga, selected_chapters, covers),
        None => no_details(),
    };

    row![main, right_panel].into()
}

pub fn search_bar<'a>(query: &'a str, placeholder: &'static str) -> Element<'a, Message> {
    let input = text_input(placeholder, query)
        .on_input(Message::SearchQueryChanged)
        .on_submit(Message::SearchSubmitted)
        .padding([8, 12])
        .width(Length::Fill);

    let mut bar = row![input].spacing(8);

    if !query.is_empty() {
        bar = bar.push(
            button(text("Clear").size(13))
                .padding([8, 12])
                .on_press(Message::ClearSearch),
        );
    }

    bar.into()
}

fn manga_card<'a>(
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
        .on_press(Message::MangaSelected(manga.clone()))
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

fn pagination<'a>(
    page_number: usize,
    is_loading: bool,
    has_next_page: bool,
) -> Element<'a, Message> {
    let prev_button = button("Previous")
        .on_press_maybe((page_number > 1 && !is_loading).then_some(Message::PrevPage));

    let page_text: Element<'a, Message> = container(text(format!("Page {}", page_number)).size(14))
        .height(Length::Shrink)
        .center_y(Length::Shrink)
        .padding([6, 10])
        .into();

    let next_button =
        button("Next").on_press_maybe((has_next_page && !is_loading).then_some(Message::NextPage));

    let popular_button: Element<'a, Message> =
        button("Popular").on_press(Message::PopularMangas).into();
    let latest_button: Element<'a, Message> =
        button("Latest").on_press(Message::LatestMangas).into();

    row![
        popular_button,
        latest_button,
        space::horizontal().width(Length::Fill),
        prev_button,
        page_text,
        next_button,
    ]
    .spacing(12)
    .into()
}

fn calc_columns(available_width: f32, card_width: f32, spacing: f32) -> usize {
    let main_padding_x: f32 = 40.0;
    let scrollbar_gutter: f32 = 16.0;
    let aw = available_width - DETAILS - main_padding_x - scrollbar_gutter;
    if aw <= card_width {
        return 1;
    }

    let cols = ((aw + spacing) / (card_width + spacing)).floor() as usize;
    cols.max(1)
}

fn details<'a>(
    manga: &'a Manga,
    chapters: &'a [Chapter],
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

    let cover_section = container(
        container(cover_image)
            .width(Length::Fixed(COVER_WIDTH))
            .height(Length::Fixed(COVER_HEIGHT))
            .clip(true)
            .style(|_theme: &Theme| container::Style {
                border: Border {
                    radius: 8.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
    )
    .width(Length::Fill)
    .center_x(Length::Fill);

    let title = text(&manga.name).size(18).wrapping(text::Wrapping::Word);

    let author_text = match (manga.author.as_deref(), manga.artist.as_deref()) {
        (Some(a), Some(ar)) if a != ar => format!("{a}, {ar}"),
        (Some(a), _) => a.to_string(),
        (None, Some(ar)) => ar.to_string(),
        (None, None) => "Unknown Author".to_string(),
    };
    let author = text(author_text)
        .size(12)
        .style(|theme: &Theme| text::Style {
            color: Some(
                theme
                    .extended_palette()
                    .background
                    .base
                    .text
                    .scale_alpha(0.65),
            ),
        });

    let status_pill = container(text(status_str(manga.status.clone())).size(11))
        .padding([4, 10])
        .style(|theme: &Theme| {
            let p = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(p.background.strong.color)),
                text_color: Some(p.background.base.text),
                border: Border {
                    radius: 12.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        });

    let description = container(
        text(
            manga
                .description
                .as_deref()
                .unwrap_or("No Description Available"),
        )
        .size(12)
        .wrapping(text::Wrapping::Word)
        .style(|theme: &Theme| text::Style {
            color: Some(
                theme
                    .extended_palette()
                    .background
                    .base
                    .text
                    .scale_alpha(0.75),
            ),
        }),
    )
    .height(Length::Fixed(72.0))
    .clip(true);

    let chapters_header = row![
        text("Chapters").size(15),
        space::horizontal().width(Length::Fill),
        text(format!("{} chapters", chapters.len()))
            .size(12)
            .style(|theme: &Theme| text::Style {
                color: Some(
                    theme
                        .extended_palette()
                        .background
                        .base
                        .text
                        .scale_alpha(0.6)
                ),
            }),
    ]
    .align_y(Alignment::Center);

    let first_five = chapters
        .iter()
        .take(5)
        .fold(column![].spacing(6), |col, ch| {
            let ch_btn = button(text(&ch.name).size(12).wrapping(text::Wrapping::Glyph))
                .width(Length::Fill)
                .padding([8, 12])
                // .on_press(Message::ChapterSelected(ch.clone()))
                .style(|theme: &Theme, status| {
                    let p = theme.extended_palette();
                    let bg = match status {
                        button::Status::Hovered => p.background.strong.color,
                        _ => p.background.weak.color,
                    };
                    button::Style {
                        background: Some(Background::Color(bg)),
                        text_color: p.background.base.text,
                        border: Border {
                            color: p.background.strong.color,
                            width: 1.0,
                            radius: 6.0.into(),
                        },
                        ..Default::default()
                    }
                });

            col.push(container(ch_btn).width(Length::Fill).clip(true))
        });

    let library_button = button(
        container(
            text("Add To Library")
                .size(13)
                .wrapping(text::Wrapping::Glyph),
        )
        .width(Length::Fill)
        .center_x(Length::Fill),
    )
    .width(Length::Fill)
    .padding([10, 14])
    .on_press(Message::AddManga((manga.clone(), chapters.to_vec())))
    .style(|theme: &Theme, status| {
        let p = theme.extended_palette();
        let bg = match status {
            button::Status::Hovered => p.primary.strong.color,
            _ => p.primary.base.color,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.primary.base.text,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    });

    let content = column![
        cover_section,
        column![title, author].spacing(2),
        status_pill,
        description,
        chapters_header,
        first_five,
        space::vertical().height(Length::Fill),
        library_button,
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill);

    container(content)
        .width(Length::Fixed(DETAILS))
        .height(Length::Fill)
        .style(|theme: &Theme| {
            let p = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(p.background.weak.color)),
                border: Border {
                    color: p.background.strong.color,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}

fn no_details<'a>() -> Element<'a, Message> {
    let handle = svg::Handle::from_memory(BOOK_SVG.to_vec());
    let img = svg(handle)
        .width(Length::Fixed(100.0))
        .height(Length::Fixed(100.0));
    let select = text("Select a manga").size(16);
    let click = text("Click any cover to view details and chapters").size(13);

    let content = column![img, select, click]
        .spacing(8)
        .align_x(Alignment::Center);

    container(content)
        .width(Length::Fixed(400.0))
        .height(Length::Fill)
        .center_x(Length::Fixed(400.0))
        .center_y(Length::Fill)
        .into()
}
