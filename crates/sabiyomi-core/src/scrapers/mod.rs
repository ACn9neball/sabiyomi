pub mod mangadex;

use crate::models::{chapter::Chapter, manga::Manga, page::Page};

#[derive(Debug, Clone)]
pub struct PagedManga {
    pub items: Vec<Manga>,
    pub has_next_page: bool,
}

#[async_trait::async_trait]
pub trait MangaSource: Send + Sync {
    fn get_unique_id(&self) -> i64;
    fn get_display_name(&self) -> &str;
    fn get_lang_code(&self) -> &str;
    async fn get_manga(&self, search_query: &str, page_number: usize)
    -> anyhow::Result<PagedManga>;
    async fn get_popular(&self, page_number: usize) -> anyhow::Result<PagedManga>;
    async fn get_latest(&self, page_number: usize) -> anyhow::Result<PagedManga>;
    async fn get_manga_details(&self, url: &str) -> anyhow::Result<(Manga, Vec<Chapter>)>;
    async fn get_chapter_pages(&self, chapter_url: &str) -> anyhow::Result<Vec<Page>>;
}
