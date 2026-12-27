use crate::{db::Database, models::chapter::Chapter};

impl Database {
    pub fn upsert_chapters(&self, manga_id: i64, chapters: &[Chapter]) -> anyhow::Result<()> {
        let mut c = self.conn.lock().unwrap();
        let tx = c.transaction()?;
        for chapter in chapters {
            let sql = "INSERT INTO chapter (manga_id, name, url, date_upload, scanlator, is_bookmarked, is_read, last_page_read, archive_path, update_at, chapter_number) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11) ON CONFLICT(manga_id, url) DO UPDATE SET name = excluded.name, date_upload = excluded.date_upload, scanlator = excluded.scanlator, chapter_number = excluded.chapter_number";
            let params = (
                &manga_id,
                &chapter.name,
                &chapter.url,
                &chapter.date_upload,
                &chapter.scanlator,
                &chapter.is_bookmarked,
                &chapter.is_read,
                &chapter.last_page_read,
                &chapter.archive_path,
                &chapter.updated_at,
                &chapter.chapter_number,
            );
            tx.execute(sql, params)?;
        }

        tx.commit()?;
        Ok(())
    }

    pub fn get_chapters_for_manga(&self, manga_id: i64) -> anyhow::Result<Vec<Chapter>> {
        let c = self.conn.lock().unwrap();
        let sql = "SELECT id, manga_id, name, url, date_upload, scanlator, is_bookmarked, is_read, last_page_read, archive_path, update_at, chapter_number FROM chapter WHERE manga_id = ?1 ORDER BY chapter_number ASC, id ASC";

        let mut r = c.prepare(sql)?;
        let rows = r.query_map([manga_id], |row| {
            Ok(Chapter {
                id: row.get(0)?,
                manga_id: row.get(1)?,
                name: row.get(2)?,
                url: row.get(3)?,
                date_upload: row.get(4)?,
                scanlator: row.get(5)?,
                is_bookmarked: row.get(6)?,
                is_read: row.get(7)?,
                last_page_read: row.get(8)?,
                archive_path: row.get(9)?,
                updated_at: row.get(10)?,
                chapter_number: row.get(11)?,
            })
        })?;
        let chapters: Vec<Chapter> = rows.collect::<rusqlite::Result<Vec<Chapter>>>()?;
        Ok(chapters)
    }

    pub fn update_chapter_progress(
        &self,
        chapter_id: i64,
        is_read: bool,
        last_page_read: i64,
    ) -> anyhow::Result<()> {
        let c = self.conn.lock().unwrap();
        c.execute(
            "UPDATE chapter SET is_read = ?1, last_page_read = ?2 WHERE id = ?3",
            (is_read, last_page_read, chapter_id),
        )?;
        Ok(())
    }
}
