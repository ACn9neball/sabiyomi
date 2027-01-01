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
        let limit: usize = 30;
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
        let limit: usize = 30;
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
        let limit: usize = 30;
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
