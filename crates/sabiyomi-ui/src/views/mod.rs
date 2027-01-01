pub mod browse;
pub mod chapters;
pub mod history;
pub mod library;
pub mod more;
pub mod reader;

use crate::{
    app::CoverState,
    message::{Message, Screen},
};
use iced::{
    Element, Length, Theme,
    widget::{Svg, button, column, container, row, rule, space, svg, text},
};
use sabiyomi_core::models::{chapter::Chapter, manga::Manga};
use std::collections::HashMap;

// const MORE_SVG: &[u8] = include_bytes!("../../../../assets/ellipsis.svg");
const BROWSER_SVG: &[u8] = include_bytes!("../../../../assets/globe.svg");
const LIBRARY_SVG: &[u8] = include_bytes!("../../../../assets/library.svg");
const HISTORY_SVG: &[u8] = include_bytes!("../../../../assets/rotate-ccw-clock.svg");
const MENU_SVG: &[u8] = include_bytes!("../../../../assets/menu.svg");
const STATISTICS_SVG: &[u8] = include_bytes!("../../../../assets/chart-no-axes-combined.svg");
const ABOUT_SVG: &[u8] = include_bytes!("../../../../assets/info.svg");
const STORAGE_SVG: &[u8] = include_bytes!("../../../../assets/database.svg");
const SETTINGS_SVG: &[u8] = include_bytes!("../../../../assets/settings.svg");
const BOOKMARK_SVG: &[u8] = include_bytes!("../../../../assets/bookmark.svg");
const DOWNLOADS_SVG: &[u8] = include_bytes!("../../../../assets/download.svg");
const UPDATES_SVG: &[u8] = include_bytes!("../../../../assets/refresh-cw.svg");

pub const COVER_WIDTH: f32 = 160.0;
pub const COVER_HEIGHT: f32 = 230.0;
const DRAWER_WIDTH: f32 = 180.0;
const SCREEN_PADDING_X: f32 = 24.0;
pub const FOOTER_HEIGHT: f32 = 44.0;
pub const CARD_HEIGHT: f32 = COVER_HEIGHT + FOOTER_HEIGHT + 9.0;
pub const CARD_WIDTH: f32 = COVER_WIDTH + 18.0;
pub const GRID_SPACING: f32 = 14.0;

pub fn view<'a>(
    active_screen: &'a Screen,
    library_manga: &'a [Manga],
    search_query: &'a String,
    manga_result: &'a [Manga],
    page_number: &'a usize,
    has_next_page: &'a bool,
    is_loading: &'a bool,
    covers: &'a HashMap<String, CoverState>,
    manga: Option<&'a Manga>,
    chapters: &'a [Chapter],
    current_cover: &'a Option<CoverState>,
    draw_open: bool,
    window_width: f32,
    local_covers: &'a HashMap<String, CoverState>,
) -> Element<'a, Message> {
    let drawer_offset = if draw_open { DRAWER_WIDTH } else { 0.0 };
    let usable_width = (window_width - drawer_offset - SCREEN_PADDING_X).max(COVER_WIDTH);

    let (header, screen_content): (&'static str, Element<'a, Message>) = match active_screen {
        Screen::Library => (
            "Library",
            library::view(library_manga, usable_width, local_covers),
        ),
        Screen::Browser => (
            "Browse",
            browse::view(
                search_query,
                manga_result,
                *page_number,
                *has_next_page,
                *is_loading,
                covers,
                usable_width,
                manga,
                chapters,
            ),
        ),
        Screen::History => ("History", history::view()),
        Screen::Storage => ("More", more::view()),
        Screen::Chapters => ("Chapters", chapters::view(manga, chapters, current_cover)),
        Screen::Reader => ("Reader", text("Manga Reader").size(28).into()),
        Screen::Statistics => ("Statistics", text("Manga Statistics").size(28).into()),
        Screen::About => ("About", text("Manga About").size(28).into()),
        Screen::Settings => ("Settings", text("Manga Settings").size(28).into()),
        Screen::Updates => ("Settings", text("Manga Settings").size(28).into()),
        Screen::Downloads => ("Settings", text("Manga Settings").size(28).into()),
        Screen::Bookmark => ("Settings", text("Manga Settings").size(28).into()),
        Screen::More => ("Settings", text("Manga Settings").size(28).into()),
    };

    let toggle = button(
        themed_icon(MENU_SVG)
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0)),
    )
    .on_press(Message::ToggleDrawer);
    let mut shell = row![];
    if draw_open {
        shell = shell.push(drawer());
    }

    let main_col = column![
        row![toggle, text(header).size(22)].spacing(12).padding(10),
        screen_content,
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    shell = shell.push(main_col);
    shell.width(Length::Fill).height(Length::Fill).into()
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

fn drawer<'a>() -> Element<'a, Message> {
    let nav_btn = |label: &'static str, icon_bytes: &'static [u8], target: Screen| {
        let content = row![
            themed_icon(icon_bytes)
                .width(Length::Fixed(18.0))
                .height(Length::Fixed(18.0)),
            text(label).size(14),
        ]
        .spacing(10)
        .align_y(iced::Alignment::Center);

        button(content)
            .width(Length::Fill)
            .padding([10, 14])
            .on_press(Message::NavigateTo(target))
    };

    let content = column![
        text("Menu").size(18),
        nav_btn("Library", LIBRARY_SVG, Screen::Library),
        nav_btn("Browse", BROWSER_SVG, Screen::Browser),
        nav_btn("Downloads", DOWNLOADS_SVG, Screen::Downloads),
        nav_btn("History", HISTORY_SVG, Screen::History),
        nav_btn("Bookmark", BOOKMARK_SVG, Screen::Bookmark),
        nav_btn("Updates", UPDATES_SVG, Screen::Updates),
        space::vertical().height(Length::Fill),
        rule::horizontal(1),
        nav_btn("Statistics", STATISTICS_SVG, Screen::Statistics),
        nav_btn("Storage", STORAGE_SVG, Screen::Storage),
        nav_btn("Settings", SETTINGS_SVG, Screen::Settings),
        nav_btn("About", ABOUT_SVG, Screen::About),
    ]
    .spacing(6)
    .padding(12)
    .width(Length::Fixed(DRAWER_WIDTH));

    container(content)
        .height(Length::Fill)
        .style(|theme: &iced::Theme| {
            let p = theme.extended_palette();
            container::Style {
                background: Some(iced::Background::Color(p.background.weak.color)),
                border: iced::Border {
                    color: p.background.strong.color,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}
