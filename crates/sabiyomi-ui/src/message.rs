use iced::{Size, widget::image};
use sabiyomi_core::{
    models::{chapter::Chapter, manga::Manga},
    scrapers::PagedManga,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Library,
    Browser,
    History,
    More,
    Reader,
    Chapters,
    Settings,
    Statistics,
    About,
}

#[derive(Debug, Clone)]
pub enum Message {
    ToggleDrawer,
    NavigateTo(Screen),
    AddManga((Manga, Vec<Chapter>)),
    AddChapters((i64, Vec<Chapter>)),
    LibraryLoaded(Result<Vec<Manga>, String>),
    SearchQueryChanged(String),
    SearchSubmitted,
    ClearSearch,
    SearchedMangas,
    SearchCompleted(Result<PagedManga, String>),
    PrevPage,
    NextPage,
    CoverLoaded(String, Result<image::Handle, String>),
    MangaSelected(Manga),
    PopularMangas,
    LatestMangas,
    GetChapters(Manga),
    ChaptersFound(Result<(Manga, Vec<Chapter>), String>),
    WindowResized(Size),
    MangaDetailsLoaded(Result<(Manga, Vec<Chapter>), String>),
}
