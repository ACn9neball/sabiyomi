use crate::db::Database;

impl Database {
    pub fn record_history(
        &self,
        manga_id: i64,
        chapter_id: i64,
        read_at: i64,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}
