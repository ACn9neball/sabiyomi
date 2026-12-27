use crate::{
    db::Database,
    download::DownloadManager,
    scrapers::{MangaSource, mangadex::MangaDex},
    storage::StorageManager,
};
use std::{collections::HashMap, sync::Arc};

pub mod db;
pub mod download;
pub mod models;
pub mod scrapers;
pub mod storage;

#[derive(Clone)]
pub struct SabiyomiCore {
    pub db: Database,
    pub storage: StorageManager,
    pub downloader: DownloadManager,
    pub sources: HashMap<String, Arc<dyn MangaSource>>,
}

impl SabiyomiCore {
    pub fn new() -> anyhow::Result<Self> {
        let storage = StorageManager::new()?;
        let db = Database::new(storage.db_path().to_str().unwrap())?;
        let mut sources: HashMap<String, Arc<dyn MangaSource>> = HashMap::new();
        let dex = MangaDex::new();
        sources.insert(dex.get_display_name().to_string(), Arc::new(dex));
        let downloader = DownloadManager::new(sources.clone(), storage.clone(), db.clone());
        let sabi = Self {
            db,
            storage,
            downloader,
            sources,
        };
        Ok(sabi)
    }
}
