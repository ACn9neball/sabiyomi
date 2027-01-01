use std::{fs::OpenOptions, io::Write, path::PathBuf};

#[derive(Debug, Clone)]
pub struct StorageManager {
    data_dir: PathBuf,
    cache_dir: PathBuf,
    state_dir: PathBuf,
}

impl StorageManager {
    pub fn new() -> anyhow::Result<Self> {
        let s = Self {
            data_dir: dirs::data_local_dir().unwrap().join("sabiyomi"),
            cache_dir: dirs::cache_dir().unwrap().join("sabiyomi"),
            state_dir: dirs::state_dir().unwrap().join("sabiyomi"),
        };
        std::fs::create_dir_all(s.data_dir.join("downloads"))?;
        std::fs::create_dir_all(s.cache_dir.join("covers"))?;
        std::fs::create_dir_all(s.cache_dir.join("pages"))?;
        std::fs::create_dir_all(&s.state_dir)?;
        Ok(s)
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("sabiyomi.db")
    }

    pub fn cover_cache_path(&self, source: &str, manga_link: &str) -> PathBuf {
        let safe_source = make_safe(source);
        let safe_manga = make_safe(manga_link);
        self.cache_dir
            .join("covers")
            .join(format!("{}_{}.jpg", safe_source, safe_manga))
    }

    pub fn chapter_download_dir(
        &self,
        source: &str,
        manga_link: &str,
        chapter_url: &str,
    ) -> PathBuf {
        self.data_dir
            .join("downloads")
            .join(make_safe(source))
            .join(make_safe(manga_link))
            .join(make_safe(chapter_url))
    }

    pub fn clear_cache(&self) -> anyhow::Result<()> {
        if self.cache_dir.exists() {
            std::fs::remove_dir_all(&self.cache_dir).unwrap();
            std::fs::create_dir_all(self.cache_dir.join("covers"))?;
            std::fs::create_dir_all(self.cache_dir.join("pages"))?;
        }

        Ok(())
    }

    fn error_log_path(&self) -> PathBuf {
        self.state_dir.join("errors.log")
    }

    pub fn log_error(&self, context: &str, err: &dyn std::fmt::Display) -> anyhow::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.error_log_path())?;

        writeln!(file, "[{context}] {err}")?;
        Ok(())
    }
}

fn make_safe(input: &str) -> String {
    let mut safe = String::new();
    for c in input.chars() {
        if !(c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            safe.push('_');
        } else {
            safe.push(c);
        }
    }
    safe
}
