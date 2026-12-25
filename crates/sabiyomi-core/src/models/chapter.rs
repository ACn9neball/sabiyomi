use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Chapter {
    pub id: Option<i64>,
    pub manga_id: Option<i64>,
    pub name: String,
    pub url: String,
    pub date_upload: Option<String>,
    pub scanlator: Option<String>,
    pub is_bookmarked: bool,
    pub is_read: bool,
    pub last_page_read: usize,
    pub archive_path: Option<String>,
    pub updated_at: Option<i64>,
    pub chapter_number: Option<f64>,
}
