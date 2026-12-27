use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Ongoing,
    Completed,
    Cancelled,
    Hiatus,
    PublishingFinished,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Manga {
    pub id: Option<i64>,
    pub name: String,
    pub link: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub artist: Option<String>,
    pub status: Status,
    pub genres: Vec<String>,
    pub favorite: bool,
    pub source: String,
    pub lang: String,
    pub date_added: i64,
    pub last_update: Option<i64>,
    pub last_read: Option<usize>,
    pub categories: Vec<i64>,
    pub is_local_archive: bool,
    pub custom_cover_from_tracker: Option<String>,
    pub smart_update_days: Option<i64>,
    pub updated_at: Option<usize>,
    pub source_id: Option<i64>,
}
