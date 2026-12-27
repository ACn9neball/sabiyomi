use crate::{db::Database, models::manga::Manga};

impl Database {
    pub fn upsert_manga(&self, manga: &Manga) -> anyhow::Result<i64> {
        let c = self.conn.lock().unwrap();
        let sql = "INSERT INTO manga (name, link, image_url, description, author, genres, artist, status, source, lang, date_added, favorite) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12) ON CONFLICT(source, link) DO UPDATE SET name = excluded.name, image_url = excluded.image_url, description = excluded.description, author = excluded.author, artist = excluded.artist, genres = excluded.genres, status = excluded.status RETURNING id";
        let params = (
            &manga.name,
            &manga.link,
            &manga.image_url,
            &manga.description,
            &manga.author,
            serde_json::to_string(&manga.genres)?,
            &manga.artist,
            serde_json::to_string(&manga.status)?,
            &manga.source,
            &manga.lang,
            &manga.date_added,
            &manga.favorite,
        );

        let r = c.query_row(sql, params, |row| row.get(0))?;
        Ok(r)
    }

    pub fn get_library_manga(&self) -> anyhow::Result<Vec<Manga>> {
        let c = self.conn.lock().unwrap();
        let sql = "SELECT id, name, link, image_url, description, author, artist, genres, favorite, source, status, lang, date_added, last_read, updated_at FROM manga WHERE favorite = 1 ORDER BY name ASC";

        let mut r = c.prepare(sql)?;
        let rows = r.query_map((), |row| {
            let genres_str: String = row.get(7)?;
            let status_str: String = row.get(10)?;
            let genres = serde_json::from_str(&genres_str).unwrap_or_default();
            let status = serde_json::from_str(&status_str).unwrap_or_default();
            Ok(Manga {
                id: row.get(0)?,
                name: row.get(1)?,
                link: row.get(2)?,
                image_url: row.get(3)?,
                description: row.get(4)?,
                author: row.get(5)?,
                artist: row.get(6)?,
                status: status,
                genres: genres,
                favorite: row.get(8)?,
                source: row.get(9)?,
                lang: row.get(11)?,
                date_added: row.get(12)?,
                last_read: row.get(13)?,
                updated_at: row.get(14)?,
                ..Default::default()
            })
        })?;
        let mangas: Vec<Manga> = rows.collect::<rusqlite::Result<Vec<Manga>>>()?;
        Ok(mangas)
    }

    pub fn set_favorite(&self, manga_id: i64, favorite: bool) -> anyhow::Result<()> {
        let c = self.conn.lock().unwrap();
        c.execute(
            "UPDATE manga SET favorite = ?1 WHERE id = ?2",
            (favorite, manga_id),
        )?;
        Ok(())
    }
}
