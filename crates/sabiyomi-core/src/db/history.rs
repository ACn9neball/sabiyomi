use crate::{
    db::Database,
    models::{chapter::Chapter, manga::Manga},
};

impl Database {
    pub fn record_history(
        &self,
        manga_id: i64,
        chapter_id: i64,
        read_at: i64,
    ) -> anyhow::Result<()> {
        let c = self.conn.lock().unwrap();
        c.execute(
            "DELETE FROM reading_history WHERE manga_id = ?1",
            (manga_id,),
        )?;

        c.execute(
            "INSERT INTO reading_history (manga_id, chapter_id, read_at) VALUES (?1, ?2, ?3)",
            (manga_id, chapter_id, read_at),
        )?;

        Ok(())
    }

    pub fn get_recent_history(&self, limit: i64) -> anyhow::Result<Vec<(Manga, Chapter, i64)>> {
        let c = self.conn.lock().unwrap();
        let sql = "SELECT m.id, m.name, m.image_url, m.source, c.id, c.name, c.url, c.chapter_number, c.last_page_read, h.read_at FROM reading_history h JOIN manga m ON h.manga_id = m.id JOIN chapter c ON h.chapter_id = c.id ORDER BY h.read_at DESC LIMIT ?1";

        let mut r = c.prepare(sql)?;
        let rows = r.query_map([limit], |row| {
            Ok((
                Manga {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    image_url: row.get(2)?,
                    source: row.get(3)?,
                    ..Default::default()
                },
                Chapter {
                    id: row.get(4)?,
                    name: row.get(5)?,
                    url: row.get(6)?,
                    last_page_read: row.get(8)?,
                    chapter_number: row.get(7)?,
                    ..Default::default()
                },
                row.get(9)?,
            ))
        })?;
        let h: Vec<(Manga, Chapter, i64)> =
            rows.collect::<rusqlite::Result<Vec<(Manga, Chapter, i64)>>>()?;
        Ok(h)
    }
}
