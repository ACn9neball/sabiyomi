use iced::{
    Color, Theme, color,
    theme::{Palette, palette},
};

pub const BG: Color = color!(0x9D4875); // --zen-main-browser-background
pub const ARROW_BG: Color = color!(0x8C6C44); // --arrowpanel-background / .urlbar-background
pub const CREAM_ACCENT: Color = color!(0xFCE9DD); // --zen-colors-primary
pub const SKY_BLUE: Color = color!(0x7DA6D4); // --lwt-sidebar-background-color
pub const BORDER: Color = color!(0x1F181F); // --zen-colors-border / --zen-primary-color
pub const TEXT_COLOR: Color = color!(0x473E46); // --lwt-text-color
pub const TAB: Color = color!(0xABD4DF); // --tab-selected-textcolor

pub fn theme() -> Theme {
    let base = Palette {
        background: BG,
        text: CREAM_ACCENT,
        primary: SKY_BLUE,
        success: color!(0xa6da95), // .identity-color-green
        warning: color!(0xeed49f), // .identity-color-yellow
        danger: color!(0xed8796),  // .identity-color-red
    };

    Theme::custom_with_fn("Custom", base, |palette| {
        let mut extended = palette::Extended::generate(palette);

        // Layered backgrounds matching your Zen layout
        extended.background.base = palette::Pair::new(BG, CREAM_ACCENT);
        extended.background.weak = palette::Pair::new(ARROW_BG, CREAM_ACCENT);
        extended.background.strong = palette::Pair::new(BORDER, CREAM_ACCENT);

        // Primary interactive buttons & active highlights
        extended.primary.base = palette::Pair::new(SKY_BLUE, BORDER);
        extended.primary.weak = palette::Pair::new(TAB, BORDER);
        extended.primary.strong = palette::Pair::new(CREAM_ACCENT, BORDER);

        // Secondary surfaces (cream bars/tracks with muted ink text)
        extended.secondary.base = palette::Pair::new(CREAM_ACCENT, TEXT_COLOR);
        extended.secondary.weak = palette::Pair::new(ARROW_BG, CREAM_ACCENT);
        extended.secondary.strong = palette::Pair::new(BORDER, CREAM_ACCENT);

        extended
    })
}
