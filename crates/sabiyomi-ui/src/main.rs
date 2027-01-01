use crate::{app::App, theme::theme};
use iced::application;

pub mod app;
pub mod message;
pub mod theme;
pub mod views;

pub fn main() -> iced::Result {
    application(App::new, App::update, App::view)
        .title("SabiYomi")
        .theme(theme())
        .subscription(App::subscription)
        .run()
}
