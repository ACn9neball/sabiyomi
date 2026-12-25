use iced::widget::{center, text};
use iced::{Element, Theme};

pub fn main() -> iced::Result {
    iced::application("SabiYomi", update, view)
        .theme(|_| Theme::Dark)
        .run()
}

#[derive(Default)]
struct State;

#[derive(Debug, Clone)]
enum Message {}

fn update(_state: &mut State, _message: Message) {}

fn view(_state: &State) -> Element<'_, Message> {
    // Calling your function from the sabiyomi-core crate!
    let greeting = sabiyomi_core::app_banner();
    center(text(greeting).size(28)).into()
}
