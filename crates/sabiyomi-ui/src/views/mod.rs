pub mod browse;
mod details;
pub mod history;
pub mod library;
pub mod more;
pub mod reader;

use crate::{
    app::CoverState,
    message::{Message, Screen},
};
use iced::{
    Alignment, Element, Length, Theme,
    widget::{Svg, button, column, container, row, svg, text},
};
use sabiyomi_core::models::manga::Manga;
use std::collections::HashMap;

const MORE_SVG: &[u8] = include_bytes!("../../../../assets/ellipsis.svg");
const BROWSER_SVG: &[u8] = include_bytes!("../../../../assets/globe.svg");
const LIBRARY_SVG: &[u8] = include_bytes!("../../../../assets/library.svg");
const HISTORY_SVG: &[u8] = include_bytes!("../../../../assets/rotate-ccw-clock.svg");
// const STATISTICS_SVG: &[u8] = include_bytes!("../../../../assets/chart-no-axes-combined.svg");
// const ABOUT_SVG: &[u8] = include_bytes!("../../../../assets/info.svg");
// const STORAGE_SVG: &[u8] = include_bytes!("../../../../assets/database.svg");
// const SETTINGS_SVG: &[u8] = include_bytes!("../../../../assets/settings.svg");

pub fn view<'a>(
    active_screen: &'a Screen,
    library_manga: &'a [Manga],
    status_message: Option<&'a str>,
    search_query: &'a String,
    manga_result: &'a [Manga],
    page_number: &'a usize,
    has_next_page: &'a bool,
    is_loading: &'a bool,
    covers: &'a HashMap<String, CoverState>,
) -> Element<'a, Message> {
    let sidebar = column![
        column![
            button(themed_icon(LIBRARY_SVG)).on_press(Message::NavigateTo(Screen::Library)),
            text("Library").size(12),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
        column![
            button(themed_icon(BROWSER_SVG)).on_press(Message::NavigateTo(Screen::Browser)),
            text("Browser").size(12),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
        column![
            button(themed_icon(HISTORY_SVG)).on_press(Message::NavigateTo(Screen::History)),
            text("History").size(12),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
        column![
            button(themed_icon(MORE_SVG)).on_press(Message::NavigateTo(Screen::More)),
            text("More").size(12),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
    ]
    .spacing(12)
    .padding(16)
    .width(180);

    let screen_content: Element<'a, Message> = match active_screen {
        Screen::Library => library::view(library_manga),
        Screen::Browser => browse::view(
            search_query,
            manga_result,
            *page_number,
            *has_next_page,
            *is_loading,
            status_message,
            covers,
        ),
        Screen::History => history::view(),
        Screen::More => more::view(),
        Screen::Details => text("Manga Details").size(28).into(),
        Screen::Reader => text("Manga Reader").size(28).into(),
    };

    let mut main_area = column![].spacing(12).padding(20).width(Length::Fill);

    if let Some(msg) = status_message {
        main_area = main_area.push(text(msg).size(14));
    }

    main_area = main_area.push(screen_content);

    container(row![sidebar, main_area].height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

pub fn themed_icon<'a>(bytes: &'static [u8]) -> Svg<'a, Theme> {
    let handle = svg::Handle::from_memory(bytes);

    svg(handle).style(|theme: &Theme, status| {
        let palette = theme.extended_palette();
        let color = match status {
            svg::Status::Hovered => palette.primary.base.color,
            svg::Status::Idle => palette.background.base.text,
        };

        svg::Style { color: Some(color) }
    })
}
