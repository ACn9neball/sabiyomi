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
    pub last_read: Option<i64>,
    pub is_local_archive: bool,
    pub updated_at: Option<i64>,
}

impl Manga {
    pub fn new() -> Self {
        Manga {
            id: None,
            name: String::new(),
            link: String::new(),
            image_url: None,
            description: None,
            author: None,
            artist: None,
            status: Status::Unknown,
            genres: Vec::new(),
            favorite: false,
            source: String::new(),
            lang: String::new(),
            date_added: 0,
            last_read: None,
            is_local_archive: false,
            updated_at: None,
        }
    }
}

pub fn status_str(status: Status) -> &'static str {
    match status {
        Status::Ongoing => "Ongoing",
        Status::PublishingFinished => "Publishing Finished",
        Status::Completed => "Completed",
        Status::Hiatus => "Hiatus",
        Status::Cancelled => "Cancelled",
        Status::Unknown => "Unknown",
    }
}
