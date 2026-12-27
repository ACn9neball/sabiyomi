use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::sync::mpsc;

use crate::{db::Database, scrapers::MangaSource, storage::StorageManager};

#[derive(Debug, Clone)]
pub struct DownloadJob {
    pub source_name: String,
    pub manga_link: String,
    pub chapter_url: String,
    pub chapter_id: Option<i64>,
}

#[derive(Clone)]
pub struct DownloadManager {
    sender: mpsc::Sender<DownloadJob>,
}

impl DownloadManager {
    pub fn new(
        sources: HashMap<String, Arc<dyn MangaSource>>,
        storage: StorageManager,
        db: Database,
    ) -> Self {
        let (sender, mut receiver) = mpsc::channel::<DownloadJob>(256);

        let client = reqwest::Client::builder()
            .user_agent("sabiyomi")
            .build()
            .unwrap_or_default();

        tokio::spawn(async move {
            while let Some(job) = receiver.recv().await {
                if let Err(err) = process_download_job(&client, &sources, &storage, &db, &job).await
                {
                    eprintln!(
                        "Failed to download chapter '{}' from '{}': {err}",
                        job.chapter_url, job.source_name
                    );
                }
            }
        });

        Self { sender }
    }

    pub fn enqueue(&self, job: DownloadJob) -> anyhow::Result<()> {
        self.sender
            .try_send(job)
            .map_err(|e| anyhow::anyhow!("Failed to enqueue download job: {e}"))
    }
}

async fn process_download_job(
    client: &reqwest::Client,
    sources: &HashMap<String, Arc<dyn MangaSource>>,
    storage: &StorageManager,
    _db: &Database,
    job: &DownloadJob,
) -> anyhow::Result<()> {
    let source = sources
        .get(&job.source_name)
        .ok_or_else(|| anyhow::anyhow!("Unknown manga source: {}", job.source_name))?;

    let pages = source.get_chapter_pages(&job.chapter_url).await?;
    let download_dir =
        storage.chapter_download_dir(&job.source_name, &job.manga_link, &job.chapter_url);

    tokio::fs::create_dir_all(&download_dir).await?;

    for (index, page) in pages.iter().enumerate() {
        let mut request = client.get(&page.url);

        for (header_key, header_val) in &page.headers {
            request = request.header(header_key, header_val);
        }

        let bytes = request.send().await?.error_for_status()?.bytes().await?;

        let ext = page
            .file_name
            .rsplit('.')
            .next()
            .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
            .unwrap_or("jpg");

        let file_path = download_dir.join(format!("{:03}.{}", index + 1, ext));
        tokio::fs::write(&file_path, &bytes).await?;

        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    Ok(())
}
