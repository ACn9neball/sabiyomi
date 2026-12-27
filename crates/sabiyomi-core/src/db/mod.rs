pub mod chapter;
pub mod history;
pub mod manga;

use std::sync::{Arc, Mutex};

use rusqlite::{Connection, Result};

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(data: &str) -> Result<Self> {
        let c = Connection::open(data)?;

        c.execute("PRAGMA foreign_keys = ON;", ())?;

        c.execute(
            "CREATE TABLE IF NOT EXISTS manga (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                link TEXT NOT NULL,
                image_url TEXT,
                description TEXT,
                author TEXT,
                artist TEXT,
                genres TEXT NOT NULL,
                favorite INTEGER NOT NULL DEFAULT 0,
                source TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'unknown',
                lang TEXT NOT NULL,
                date_added INTEGER NOT NULL,
                last_read INTEGER,
                is_local_archive INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER,
                UNIQUE(source, link)
            )",
            (),
        )?;

        c.execute(
            "CREATE TABLE IF NOT EXISTS chapter (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                manga_id INTEGER NOT NULL REFERENCES manga(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                url TEXT NOT NULL,
                date_upload TEXT,
                scanlator TEXT,
                is_bookmarked INTEGER NOT NULL DEFAULT 0,
                is_read INTEGER NOT NULL DEFAULT 0,
                last_page_read INTEGER NOT NULL DEFAULT 0,
                archive_path TEXT,
                update_at INTEGER,
                chapter_number REAL,
                UNIQUE(manga_id, url)
        )",
            (),
        )?;

        c.execute(
            "CREATE TABLE IF NOT EXISTS reading_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                manga_id INTEGER NOT NULL REFERENCES manga(id) ON DELETE CASCADE,
                chapter_id INTEGER NOT NULL REFERENCES chapter(id) ON DELETE CASCADE,
                read_at INTEGER NOT NULL
        )",
            (),
        )?;
        Ok(Self {
            conn: Arc::new(Mutex::new(c)),
        })
    }
}
