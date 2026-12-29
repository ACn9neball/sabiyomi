use crate::{
    models::{
        chapter::Chapter,
        manga::{Manga, Status},
        page::Page,
    },
    scrapers::{MangaSource, PagedManga},
};
use serde::Deserialize;
use std::collections::HashMap;

pub struct MangaDex {
    pub client: reqwest::Client,
    pub base_url: String,
    pub lang: String,
}

#[derive(Deserialize)]
struct Response<T> {
    data: T,
    total: Option<usize>,
}

#[derive(Deserialize)]
struct Data {
    id: String,
    attributes: Attributes,
    relationships: Vec<Relationship>,
}

#[derive(Deserialize)]
struct TagAttributes {
    name: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Tag {
    attributes: TagAttributes,
}

#[derive(Deserialize)]
struct Attributes {
    title: HashMap<String, String>,
    description: Option<HashMap<String, String>>,
    status: Status,
    tags: Vec<Tag>,
}

#[derive(Deserialize)]
struct Relationship {
    id: String,
    #[serde(rename = "type")]
    rel_type: String,
    attributes: Option<RelationshipAttributes>,
}

#[derive(Deserialize)]
struct RelationshipAttributes {
    #[serde(rename = "fileName")]
    file_name: Option<String>,
    name: Option<String>,
}

#[derive(Deserialize)]
struct ChapterData {
    id: String,
    attributes: ChapterAttributes,
    relationships: Vec<Relationship>,
}

#[derive(Deserialize)]
struct ChapterAttributes {
    title: Option<String>,
    chapter: Option<String>,
    #[serde(rename = "publishAt")]
    publish_at: Option<String>,
    pages: Option<usize>,
}

#[derive(Deserialize)]
struct AtHomeResponse {
    #[serde(rename = "baseUrl")]
    base_url: String,
    chapter: AtHomeChapter,
}

#[derive(Deserialize)]
struct AtHomeChapter {
    hash: String,
    data: Vec<String>,
    #[serde(rename = "dataSaver")]
    data_saver: Vec<String>,
}

#[async_trait::async_trait]
impl MangaSource for MangaDex {
    fn get_unique_id(&self) -> i64 {
        1
    }
    fn get_display_name(&self) -> &str {
        "MangaDex"
    }
    fn get_lang_code(&self) -> &str {
        &self.lang
    }
    async fn get_manga(
        &self,
        search_query: &str,
        page_number: usize,
    ) -> anyhow::Result<PagedManga> {
        let limit: usize = 28;
        let offset = page_number.saturating_sub(1) * limit;

        let parameters = [
            ("title", search_query),
            ("limit", &limit.to_string()),
            ("offset", &offset.to_string()),
            ("includes[]", "cover_art"),
            ("includes[]", "author"),
            ("includes[]", "artist"),
            ("order[relevance]", "desc"),
        ];

        let response: Response<Vec<Data>> = self
            .client
            .get(format!("{}/manga", self.base_url))
            .query(&parameters)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let has_next_page = offset + response.data.len() < response.total.unwrap_or(0);
        let items: Vec<Manga> = response
            .data
            .into_iter()
            .map(|item| {
                let manga = self.map_data_to_manga(item, true);
                manga
            })
            .collect();
        Ok(PagedManga {
            items,
            has_next_page,
        })
    }
    async fn get_popular(&self, page_number: usize) -> anyhow::Result<PagedManga> {
        let limit: usize = 20;
        let offset = page_number.saturating_sub(1) * limit;

        let parameters = [
            ("limit", &limit.to_string()),
            ("offset", &offset.to_string()),
            ("includes[]", &"cover_art".to_string()),
            ("includes[]", &"author".to_string()),
            ("includes[]", &"artist".to_string()),
            ("order[followedCount]", &"desc".to_string()),
        ];

        let response: Response<Vec<Data>> = self
            .client
            .get(format!("{}/manga", self.base_url))
            .query(&parameters)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let has_next_page = offset + response.data.len() < response.total.unwrap_or(0);
        let items: Vec<Manga> = response
            .data
            .into_iter()
            .map(|item| {
                let manga = self.map_data_to_manga(item, true);
                manga
            })
            .collect();
        Ok(PagedManga {
            items,
            has_next_page,
        })
    }
    async fn get_latest(&self, page_number: usize) -> anyhow::Result<PagedManga> {
        let limit: usize = 20;
        let offset = page_number.saturating_sub(1) * limit;

        let parameters = [
            ("limit", &limit.to_string()),
            ("offset", &offset.to_string()),
            ("includes[]", &"cover_art".to_string()),
            ("includes[]", &"author".to_string()),
            ("includes[]", &"artist".to_string()),
            ("order[latestUploadedChapter]", &"desc".to_string()),
        ];

        let response: Response<Vec<Data>> = self
            .client
            .get(format!("{}/manga", self.base_url))
            .query(&parameters)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let has_next_page = offset + response.data.len() < response.total.unwrap_or(0);
        let items: Vec<Manga> = response
            .data
            .into_iter()
            .map(|item| {
                let manga = self.map_data_to_manga(item, true);
                manga
            })
            .collect();
        Ok(PagedManga {
            items,
            has_next_page,
        })
    }

    async fn get_manga_details(&self, url: &str) -> anyhow::Result<(Manga, Vec<Chapter>)> {
        let manga_parameters = [
            ("includes[]", &"cover_art".to_string()),
            ("includes[]", &"author".to_string()),
            ("includes[]", &"artist".to_string()),
        ];

        let manga_response: Response<Data> = self
            .client
            .get(format!("{}/manga/{}", self.base_url, url))
            .query(&manga_parameters)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let manga: Manga = self.map_data_to_manga(manga_response.data, false);

        let chapter_parameters = [
            ("translatedLanguage[]", &self.lang.to_string()),
            ("order[chapter]", &"asc".to_string()),
            ("limit", &"100".to_string()),
            ("includes[]", &"scanlation_group".to_string()),
        ];

        let chapter_response: Response<Vec<ChapterData>> = self
            .client
            .get(format!("{}/manga/{}/feed", self.base_url, url))
            .query(&chapter_parameters)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let chapters: Vec<Chapter> = chapter_response
            .data
            .into_iter()
            .map(|item| {
                let num = item.attributes.chapter.as_deref();
                let chapter_number: Option<f64> = num.and_then(|f| f.parse::<f64>().ok());
                let title = item
                    .attributes
                    .title
                    .as_deref()
                    .filter(|s| !s.trim().is_empty());

                let name: String = match (num, title) {
                    (Some(num), Some(title)) => format!("Ch {}: {}", num, title),
                    (Some(num), None) => format!("Ch {}", num),
                    (None, Some(title)) => format!("{}", title),
                    (None, None) => "Oneshot".to_string(),
                };

                let scanlator = item
                    .relationships
                    .iter()
                    .find(|a| a.rel_type == "scanlation_group")
                    .and_then(|a| a.attributes.as_ref()?.name.clone());

                Chapter {
                    name,
                    url: item.id,
                    date_upload: item.attributes.publish_at,
                    scanlator,
                    chapter_number,
                    ..Default::default()
                }
            })
            .collect();

        Ok((manga, chapters))
    }

    async fn get_chapter_pages(&self, chapter_url: &str) -> anyhow::Result<Vec<Page>> {
        let response: AtHomeResponse = self
            .client
            .get(format!("{}/at-home/server/{}", self.base_url, chapter_url))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let pages: Vec<Page> = response
            .chapter
            .data
            .into_iter()
            .enumerate()
            .map(|(i, file_name)| Page {
                url: format!(
                    "{}/data/{}/{}",
                    response.base_url, response.chapter.hash, file_name
                ),
                file_name,
                index: i,
                ..Default::default()
            })
            .collect();
        Ok(pages)
    }
}

impl MangaDex {
    pub fn new() -> Self {
        let dex = Self {
            client: reqwest::Client::builder()
                .user_agent("sabiyomi")
                .build()
                .unwrap(),
            base_url: String::from("https://api.mangadex.org"),
            lang: String::from("en"),
        };

        dex
    }

    fn map_data_to_manga(&self, item: Data, thumbnail: bool) -> Manga {
        let name = item
            .attributes
            .title
            .get(&self.lang)
            .or_else(|| item.attributes.title.values().next())
            .cloned()
            .unwrap_or_default();
        let description = item
            .attributes
            .description
            .as_ref()
            .and_then(|desc_map| desc_map.get(&self.lang))
            .cloned();
        let genres = item
            .attributes
            .tags
            .iter()
            .filter_map(|t| t.attributes.name.get(&self.lang))
            .cloned()
            .collect();

        let image_url: Option<String>;
        if thumbnail {
            image_url = item
                .relationships
                .iter()
                .find(|r| r.rel_type == "cover_art")
                .and_then(|r| r.attributes.as_ref()?.file_name.as_deref())
                .map(|file_name| {
                    format!(
                        "https://uploads.mangadex.org/covers/{}/{}.256.jpg",
                        item.id, file_name
                    )
                });
        } else {
            image_url = item
                .relationships
                .iter()
                .find(|r| r.rel_type == "cover_art")
                .and_then(|r| r.attributes.as_ref()?.file_name.as_deref())
                .map(|file_name| format!("https://uploads.mangadex.org/{}/{}", item.id, file_name));
        }

        let artist = item
            .relationships
            .iter()
            .find(|a| a.rel_type == "artist")
            .and_then(|a| a.attributes.as_ref()?.name.clone());
        let author = item
            .relationships
            .iter()
            .find(|a| a.rel_type == "author")
            .and_then(|a| a.attributes.as_ref()?.name.clone());

        Manga {
            name,
            link: item.id,
            image_url,
            description,
            author,
            artist,
            status: item.attributes.status,
            genres,
            source: self.get_display_name().to_string(),
            lang: self.get_lang_code().to_string(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata() {
        let dex = MangaDex::new();
        assert_eq!(dex.get_unique_id(), 1);
        assert_eq!(dex.get_display_name(), "MangaDex");
        assert_eq!(dex.get_lang_code(), "en");
    }

    #[test]
    fn test_map_data_to_manga() {
        let dex = MangaDex::new();
        let raw_json = r#"{
            "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
            "attributes": {
                "title": { "en": "Test Manga" },
                "description": { "en": "A great test story." },
                "status": "ongoing",
                "tags": [
                    { "attributes": { "name": { "en": "Action" } } },
                    { "attributes": { "name": { "en": "Fantasy" } } }
                ]
            },
            "relationships": [
                {
                    "id": "rel-1",
                    "type": "cover_art",
                    "attributes": { "fileName": "cover.jpg" }
                },
                {
                    "id": "rel-2",
                    "type": "author",
                    "attributes": { "name": "Jane Doe" }
                },
                {
                    "id": "rel-3",
                    "type": "artist",
                    "attributes": { "name": "John Smith" }
                }
            ]
        }"#;

        let data: Data = serde_json::from_str(raw_json).expect("Failed to deserialize Data");
        let manga = dex.map_data_to_manga(data, true);

        assert_eq!(manga.name, "Test Manga");
        assert_eq!(manga.link, "a1b2c3d4-e5f6-7890-abcd-ef1234567890");
        assert_eq!(manga.description.as_deref(), Some("A great test story."));
        assert_eq!(manga.author.as_deref(), Some("Jane Doe"));
        assert_eq!(manga.artist.as_deref(), Some("John Smith"));
        assert_eq!(manga.genres, vec!["Action", "Fantasy"]);
        assert!(manga.image_url.unwrap().ends_with("cover.jpg.256.jpg"));
    }

    #[test]
    fn test_chapter_deserialization() {
        let raw_json = r#"{
            "data": [
                {
                    "id": "chap-uuid-1",
                    "attributes": {
                        "title": "The Beginning",
                        "chapter": "1",
                        "publishAt": "2025-01-01T00:00:00+00:00",
                        "pages": 24
                    },
                    "relationships": [
                        {
                            "id": "group-1",
                            "type": "scanlation_group",
                            "attributes": { "name": "Test Scans" }
                        }
                    ]
                }
            ],
            "total": 1
        }"#;

        let res: Response<Vec<ChapterData>> =
            serde_json::from_str(raw_json).expect("Failed to deserialize ChapterData");
        assert_eq!(res.data.len(), 1);
        assert_eq!(res.data[0].id, "chap-uuid-1");
        assert_eq!(res.data[0].attributes.chapter.as_deref(), Some("1"));
    }

    #[test]
    fn test_at_home_deserialization() {
        let raw_json = r#"{
            "baseUrl": "https://mangadex.org",
            "chapter": {
                "hash": "abc123hash",
                "data": ["1-page.png", "2-page.png"],
                "dataSaver": ["1-saver.jpg", "2-saver.jpg"]
            }
        }"#;

        let res: AtHomeResponse =
            serde_json::from_str(raw_json).expect("Failed to deserialize AtHomeResponse");
        assert_eq!(res.chapter.hash, "abc123hash");
        assert_eq!(res.chapter.data.len(), 2);
    }

    // --- Live Network Integration Tests ---
    // Run with: cargo test -- --ignored --nocapture

    #[tokio::test]
    #[ignore]
    async fn test_live_mangadex_flow() -> anyhow::Result<()> {
        let mut dex = MangaDex::new();
        // Ensure we hit the API subdomain for live tests
        dex.base_url = String::from("https://api.mangadex.org");

        // 1. Search
        let search_res = dex.get_manga("Berserk", 1).await?;
        assert!(!search_res.items.is_empty(), "Search returned no items");
        let first_manga = &search_res.items[0];
        println!("Found manga: {} ({})", first_manga.name, first_manga.link);

        // 2. Popular & Latest
        let popular = dex.get_popular(1).await?;
        assert!(!popular.items.is_empty());

        let latest = dex.get_latest(1).await?;
        assert!(!latest.items.is_empty());

        // 3. Details & Chapters
        let (details, chapters) = dex.get_manga_details(&first_manga.link).await?;
        assert_eq!(details.link, first_manga.link);
        assert!(
            !chapters.is_empty(),
            "Expected at least one English chapter"
        );
        println!("First chapter: {} ({})", chapters[0].name, chapters[0].url);

        // 4. Chapter Pages
        let pages = dex.get_chapter_pages(&chapters[0].url).await?;
        assert!(!pages.is_empty(), "Expected at least one page");
        println!("First page URL: {}", pages[0].url);

        Ok(())
    }
}
