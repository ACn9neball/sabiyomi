use iced::{Theme, application};

use crate::app::App;

pub mod app;
pub mod message;
pub mod theme;
pub mod views;

fn theme(_state: &App) -> iced::Theme {
    Theme::TokyoNight
}

pub fn main() -> iced::Result {
    application(App::new, App::update, App::view)
        .title("SabiYomi")
        .theme(theme)
        .run()
}
