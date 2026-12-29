use crate::{app::CoverState, message::Message};
use iced::{
    Element, Length,
    widget::{button, column, container, image, row, scrollable, text, text_input},
};
use sabiyomi_core::models::manga::Manga;
use std::collections::HashMap;

const GRID_COLUMNS: usize = 7;
const COVER_WIDTH: f32 = 160.0;
const COVER_HEIGHT: f32 = 230.0;

pub fn view<'a>(
    search_query: &'a str,
    manga_result: &'a [Manga],
    page_number: usize,
    has_next_page: bool,
    is_loading: bool,
    error_message: Option<&'a str>,
    covers: &'a HashMap<String, CoverState>,
) -> Element<'a, Message> {
    let top_bar = search_bar(search_query, "Search manga...");

    let content: Element<'a, Message> = if is_loading {
        text("Searching...").into()
    } else if let Some(err) = error_message {
        text(format!("Error: {err}")).into()
    } else if manga_result.is_empty() {
        text("No manga found.").into()
    } else {
        let rows = manga_result.chunks(GRID_COLUMNS).map(|chunk| {
            let mut r = row![].spacing(14);
            for manga in chunk {
                r = r.push(manga_card(manga, covers));
            }
            // Pad the last row so cards keep consistent width
            for _ in chunk.len()..GRID_COLUMNS {
                r = r.push(container(text("")).width(Length::Fixed(COVER_WIDTH)));
            }
            r.into()
        });

        scrollable(column(rows).spacing(14))
            .height(Length::Fill)
            .into()
    };

    let prev_button = button("Previous")
        .on_press_maybe((page_number > 1 && !is_loading).then_some(Message::PrevPage));

    let next_button =
        button("Next").on_press_maybe((has_next_page && !is_loading).then_some(Message::NextPage));

    let pagination = row![
        prev_button,
        text(format!("Page {}", page_number)),
        next_button,
    ]
    .spacing(12);

    column![top_bar, content, pagination]
        .spacing(16)
        .padding(20)
        .into()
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
    let cover_widget: Element<'a, Message> =
        match manga.image_url.as_ref().and_then(|u| covers.get(u)) {
            Some(CoverState::Loaded(handle)) => image(handle.clone())
                .width(Length::Fixed(COVER_WIDTH))
                .height(Length::Fixed(COVER_HEIGHT))
                .content_fit(iced::ContentFit::Cover)
                .into(),
            Some(CoverState::Loading) => container(text("Loading...").size(12))
                .width(Length::Fixed(COVER_WIDTH))
                .height(Length::Fixed(COVER_HEIGHT))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into(),
            _ => container(text("No Cover").size(12))
                .width(Length::Fixed(COVER_WIDTH))
                .height(Length::Fixed(COVER_HEIGHT))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into(),
        };

    let card_body = column![
        cover_widget,
        text(&manga.name)
            .size(13)
            .wrapping(text::Wrapping::WordOrGlyph),
    ]
    .spacing(6)
    .width(Length::Fixed(COVER_WIDTH));

    button(card_body)
        .padding(6)
        .on_press(Message::MangaSelected(manga.clone()))
        .into()
}
