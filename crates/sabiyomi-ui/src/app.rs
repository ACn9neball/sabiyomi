use crate::message::{
    Message::{self},
    Screen,
};
use iced::{Element, Task, widget::image};
use sabiyomi_core::{
    SabiyomiCore,
    models::manga::Manga,
    scrapers::{MangaSource, mangadex::MangaDex},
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
    status_message: Option<String>,
    search_query: String,
    page_number: usize,
    source: Arc<dyn MangaSource>,
    mangas_result: Vec<Manga>,
    has_next_manga: bool,
    is_loading: bool,
    covers: HashMap<String, CoverState>,
    selected_manga: Option<Manga>,
    current_search: Option<String>,
}

impl App {
    pub fn new() -> (Self, iced::Task<Message>) {
        let core = SabiyomiCore::new().expect("Failed 2 initialize sabiyomi core");
        let active_screen = Screen::Library;
        let library_manga = Vec::new();
        let status_message = None;
        let search_query = String::new();
        let page_number = 1;
        let mangas_result = Vec::new();
        let source = Arc::new(MangaDex::new());
        let has_next_manga = false;
        let is_loading = false;
        let covers = HashMap::new();
        let selected_manga = None;
        let current_search = None;

        let db = core.db.clone();
        let initial_task = Task::perform(
            async move { db.get_library_manga().map_err(|e| e.to_string()) },
            Message::LibraryLoaded,
        );
        let app = App {
            core,
            active_screen,
            library_manga,
            status_message,
            search_query,
            page_number,
            source,
            mangas_result,
            has_next_manga,
            is_loading,
            covers,
            selected_manga,
            current_search,
        };
        (app, initial_task)
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::NavigateTo(screen) => {
                self.active_screen = screen;
                self.status_message = None;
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
                self.status_message = None;
                Task::none()
            }
            Message::LibraryLoaded(Err(err)) => {
                self.status_message = Some(err);
                Task::none()
            }
            Message::SearchQueryChanged(query) => {
                self.search_query = query;
                self.status_message = None;
                Task::none()
            }
            Message::SearchSubmitted => {
                self.page_number = 1;
                self.update(Message::SearchedMangas)
            }
            Message::ClearSearch => {
                self.search_query.clear();
                self.status_message = None;
                Task::none()
            }
            Message::SearchedMangas => {
                self.is_loading = true;
                let source = self.source.clone();
                let page_number = self.page_number;
                let search_query = self.search_query.clone();
                self.status_message = None;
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
                self.status_message = Some(err);
                self.is_loading = false;
                self.page_number = 1;
                Task::none()
            }
            Message::NextPage => {
                self.status_message = None;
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
                self.status_message = None;
                if self.page_number > 1 && !self.is_loading {
                    self.page_number -= 1;
                    self.update(Message::SearchedMangas)
                } else {
                    Task::none()
                }
            }
            Message::CoverLoaded(url, res) => {
                let state = match res {
                    Ok(handle) => CoverState::Loaded(handle),
                    Err(_) => CoverState::Failed,
                };
                self.covers.insert(url, state);
                Task::none()
            }
            Message::MangaSelected(manga) => {
                self.selected_manga = Some(manga);
                self.active_screen = Screen::Details;
                Task::none()
            }
            Message::PopularMangas => {
                self.is_loading = true;
                let source = self.source.clone();
                let page_number = self.page_number;
                self.status_message = None;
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
                self.status_message = None;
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
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        crate::views::view(
            &self.active_screen,
            &self.library_manga,
            self.status_message.as_deref(),
            &self.search_query,
            &self.mangas_result,
            &self.page_number,
            &self.has_next_manga,
            &self.is_loading,
            &self.covers,
        )
    }
}
