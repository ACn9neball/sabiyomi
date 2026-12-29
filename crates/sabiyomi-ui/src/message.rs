use iced::widget::image;
use sabiyomi_core::{models::manga::Manga, scrapers::PagedManga};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Library,
    Browser,
    History,
    More,
    Reader,
    Details,
}

#[derive(Debug, Clone)]
pub enum Message {
    NavigateTo(Screen),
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
}
