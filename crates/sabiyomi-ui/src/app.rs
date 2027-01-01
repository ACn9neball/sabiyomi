use crate::message::{
    Message::{self},
    Screen,
};
use iced::{Element, Subscription, Task, widget::image, window};
use sabiyomi_core::{
    SabiyomiCore,
    models::{chapter::Chapter, manga::Manga},
    scrapers::{MangaSource, mangadex::MangaDex},
    storage::StorageManager,
};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone)]
pub enum CoverState {
    Loading,
    Loaded(image::Handle),
    Failed,
}

pub struct App {
    core: SabiyomiCore,
    active_screen: Screen,
    library_manga: Vec<Manga>,
    search_query: String,
    page_number: usize,
    source: Arc<dyn MangaSource>,
    mangas_result: Vec<Manga>,
    has_next_manga: bool,
    is_loading: bool,
    covers: HashMap<String, CoverState>,
    current_search: Option<String>,
    current_cover: Option<CoverState>,
    draw_open: bool,
    window_width: f32,
    selected_manga: Option<Manga>,
    selected_chapters: Vec<Chapter>,
    storage: StorageManager,
    local_covers: HashMap<String, CoverState>,
}

impl App {
    pub fn new() -> (Self, iced::Task<Message>) {
        let core = SabiyomiCore::new().expect("Failed 2 initialize sabiyomi core");
        let active_screen = Screen::Library;
        let library_manga = Vec::new();
        let search_query = String::new();
        let page_number = 1;
        let mangas_result = Vec::new();
        let source = Arc::new(MangaDex::new());
        let has_next_manga = false;
        let is_loading = false;
        let covers = HashMap::new();
        let local_covers = HashMap::new();
        let current_search = None;
        let selected_manga = None;
        let selected_chapters = Vec::new();
        let current_cover = None;
        let draw_open = false;
        let window_width: f32 = 0.0;
        let s = StorageManager::new();
        let storage = s.unwrap();

        let db = core.db.clone();
        let initial_task = Task::perform(
            async move { db.get_library_manga().map_err(|e| e.to_string()) },
            Message::LibraryLoaded,
        );
        let app = App {
            core,
            active_screen,
            library_manga,
            search_query,
            page_number,
            source,
            mangas_result,
            has_next_manga,
            is_loading,
            covers,
            current_search,
            current_cover,
            draw_open,
            window_width,
            selected_manga,
            selected_chapters,
            storage,
            local_covers,
        };
        (app, initial_task)
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::NavigateTo(screen) => {
                self.active_screen = screen;
                let db = self.core.clone().db;
                if self.active_screen == Screen::Library {
                    Task::perform(
                        async move { db.get_library_manga().map_err(|e| e.to_string()) },
                        Message::LibraryLoaded,
                    )
                } else {
                    Task::none()
                }
            }
            Message::LibraryLoaded(Ok(mangas)) => {
                self.library_manga = mangas;
                self.is_loading = false;

                let client = reqwest::Client::builder()
                    .user_agent("sabiyomi")
                    .build()
                    .ok();

                let mut tasks = Vec::new();
                if let Some(client) = client {
                    for manga in &self.library_manga {
                        let Some(url) = manga.image_url.as_ref() else {
                            continue;
                        };
                        if self.local_covers.contains_key(url) {
                            continue;
                        }
                        self.local_covers
                            .insert(url.to_string(), CoverState::Loading);

                        let url_clone = url.clone();
                        let url_for_request = url_clone.clone();
                        let client = client.clone();
                        tasks.push(Task::perform(
                            async move {
                                let bytes = client
                                    .get(&url_for_request)
                                    .send()
                                    .await
                                    .map_err(|e| e.to_string())?
                                    .error_for_status()
                                    .map_err(|e| e.to_string())?
                                    .bytes()
                                    .await
                                    .map_err(|e| e.to_string())?;
                                Ok(image::Handle::from_bytes(bytes.to_vec()))
                            },
                            move |res| Message::LibraryCoverLoaded(url_clone, res),
                        ));
                    }
                }
                Task::batch(tasks)
            }
            Message::LibraryCoverLoaded(url, res) => {
                let state = match res {
                    Ok(handle) => CoverState::Loaded(handle),
                    Err(_) => CoverState::Failed,
                };
                self.local_covers.insert(url.clone(), state.clone());
                Task::none()
            }
            Message::LibraryLoaded(Err(err)) => {
                let _ = self.storage.log_error("Library Loaded", &err);
                Task::none()
            }
            Message::AddManga((mut manga, chapters)) => {
                manga.favorite = true;
                let db = self.core.clone().db;
                Task::perform(
                    async move { db.upsert_manga(&manga).map_err(|e| e.to_string()) },
                    move |res| match res {
                        Ok(id) => Message::AddChapters((id, chapters)),
                        Err(err) => Message::LibraryLoaded(Err(err)),
                    },
                )
            }
            Message::AddChapters((id, chapters)) => {
                let db = self.core.clone().db;
                let _ = db.upsert_chapters(id, &chapters);
                let db = self.core.clone().db;
                Task::perform(
                    async move { db.get_library_manga().map_err(|e| e.to_string()) },
                    Message::LibraryLoaded,
                )
            }
            Message::SearchQueryChanged(query) => {
                self.search_query = query;
                Task::none()
            }
            Message::SearchSubmitted => {
                self.page_number = 1;
                self.update(Message::SearchedMangas)
            }
            Message::ClearSearch => {
                self.search_query.clear();
                Task::none()
            }
            Message::SearchedMangas => {
                self.is_loading = true;
                let source = self.source.clone();
                let page_number = self.page_number;
                let search_query = self.search_query.clone();
                self.current_search = Some(String::from("SEARCH"));
                Task::perform(
                    async move {
                        source
                            .get_manga(&search_query, page_number)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::SearchCompleted,
                )
            }
            Message::SearchCompleted(Ok(page_manga)) => {
                self.mangas_result = page_manga.items;
                self.has_next_manga = page_manga.has_next_page;
                self.is_loading = false;

                let client = reqwest::Client::builder()
                    .user_agent("sabiyomi")
                    .build()
                    .ok();

                let mut tasks = Vec::new();
                if let Some(client) = client {
                    for manga in &self.mangas_result {
                        let Some(url) = manga.image_url.as_ref() else {
                            continue;
                        };
                        if self.covers.contains_key(url) {
                            continue;
                        }
                        self.covers.insert(url.to_string(), CoverState::Loading);

                        let url_clone = url.clone();
                        let url_for_request = url_clone.clone();
                        let client = client.clone();
                        tasks.push(Task::perform(
                            async move {
                                let bytes = client
                                    .get(&url_for_request)
                                    .send()
                                    .await
                                    .map_err(|e| e.to_string())?
                                    .error_for_status()
                                    .map_err(|e| e.to_string())?
                                    .bytes()
                                    .await
                                    .map_err(|e| e.to_string())?;
                                Ok(image::Handle::from_bytes(bytes.to_vec()))
                            },
                            move |res| Message::CoverLoaded(url_clone, res),
                        ));
                    }
                }
                Task::batch(tasks)
            }
            Message::SearchCompleted(Err(err)) => {
                let _ = self.storage.log_error("Search Completed", &err);
                self.is_loading = false;
                self.page_number = 1;
                Task::none()
            }
            Message::NextPage => {
                if self.has_next_manga && !self.is_loading {
                    self.page_number += 1;
                    match &self.current_search {
                        Some(cs) => match cs.as_str() {
                            "SEARCH" => self.update(Message::SearchedMangas),
                            "POPULAR" => self.update(Message::PopularMangas),
                            "LATEST" => self.update(Message::LatestMangas),
                            _ => Task::none(),
                        },
                        None => Task::none(),
                    }
                } else {
                    Task::none()
                }
            }
            Message::PrevPage => {
                if self.page_number > 1 && !self.is_loading {
                    self.page_number -= 1;
                    match &self.current_search {
                        Some(cs) => match cs.as_str() {
                            "SEARCH" => self.update(Message::SearchedMangas),
                            "POPULAR" => self.update(Message::PopularMangas),
                            "LATEST" => self.update(Message::LatestMangas),
                            _ => Task::none(),
                        },
                        None => Task::none(),
                    }
                } else {
                    Task::none()
                }
            }
            Message::CoverLoaded(url, res) => {
                let state = match res {
                    Ok(handle) => CoverState::Loaded(handle),
                    Err(_) => CoverState::Failed,
                };
                self.covers.insert(url.clone(), state.clone());
                self.current_cover = self
                    .selected_manga
                    .as_ref()
                    .and_then(|m| m.image_url.as_ref())
                    .filter(|u| *u == &url)
                    .map(|_| state);
                Task::none()
            }
            Message::MangaSelected(manga) => {
                self.selected_manga = Some(manga.clone());
                self.selected_chapters.clear();

                let source = self.source.clone();
                let id_or_url = manga.link.clone();

                Task::perform(
                    async move {
                        source
                            .get_manga_details(&id_or_url)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::MangaDetailsLoaded,
                )
            }
            Message::PopularMangas => {
                self.is_loading = true;
                let source = self.source.clone();
                let page_number = self.page_number;
                self.current_search = Some(String::from("POPULAR"));
                Task::perform(
                    async move {
                        source
                            .get_popular(page_number)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::SearchCompleted,
                )
            }
            Message::LatestMangas => {
                self.is_loading = true;
                let source = self.source.clone();
                let page_number = self.page_number;
                self.current_search = Some(String::from("LATEST"));
                Task::perform(
                    async move {
                        source
                            .get_latest(page_number)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::SearchCompleted,
                )
            }
            Message::GetChapters(manga) => {
                let source = self.source.clone();
                Task::perform(
                    async move {
                        source
                            .get_manga_details(&manga.link)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::ChaptersFound,
                )
            }
            Message::ChaptersFound(Ok((manga, chapters))) => {
                self.selected_chapters = chapters;
                self.selected_manga = Some(manga);
                Task::none()
            }
            Message::ChaptersFound(Err(err)) => {
                let _ = self.storage.log_error("Chapters Found", &err);
                self.is_loading = false;
                self.page_number = 1;
                Task::none()
            }
            Message::ToggleDrawer => {
                if self.draw_open {
                    self.draw_open = false;
                } else {
                    self.draw_open = true;
                }
                Task::none()
            }
            Message::WindowResized(size) => {
                self.window_width = size.width;
                Task::none()
            }
            Message::MangaDetailsLoaded(result) => {
                match result {
                    Ok((full_manga, chapters)) => {
                        // Optional: keep the cached thumbnail URL if the detail response uses a full-res URL
                        self.selected_manga = Some(full_manga);
                        self.selected_chapters = chapters;
                    }
                    Err(err) => {
                        let _ = self.storage.log_error("Manga Details", &err);
                    }
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::views::view(
            &self.active_screen,
            &self.library_manga,
            &self.search_query,
            &self.mangas_result,
            &self.page_number,
            &self.has_next_manga,
            &self.is_loading,
            &self.covers,
            self.selected_manga.as_ref(),
            &self.selected_chapters,
            &self.current_cover,
            self.draw_open,
            self.window_width,
            &self.local_covers,
        )
    }

    pub fn subscription(&self) -> Subscription<Message> {
        window::resize_events().map(|(_id, size)| Message::WindowResized(size))
    }
}
