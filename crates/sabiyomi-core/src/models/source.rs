use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum SourceCodeLanguage {
    #[default]
    Dart,
    Javascript,
    Mihon,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Source {
    pub id: Option<i64>,
    pub name: String,
    pub base_url: String,
    pub lang: String,
    pub is_active: bool,
    pub is_added: bool,
    pub is_pinned: bool,
    pub is_nsfw: bool,
    pub source_code: String,
    pub source_code_url: String,
    pub type_source: String,
    pub icon_url: Option<String>,
    pub is_full_data: bool,
    pub has_cloudflare: bool,
    pub last_used: bool,
    pub date_format: Option<String>,
    pub date_format_locale: Option<String>,
    pub api_url: String,
    pub version: String,
    pub version_last: Option<String>,
    pub headers: Option<String>,
    pub support_latest: bool,
    pub filter_list: Option<String>,
    pub preference_list: Option<String>,
    pub app_min_ver_req: Option<String>,
    pub additional_params: Option<String>,
    pub is_local: bool,
    pub is_obsolete: bool,
    pub source_code_language: SourceCodeLanguage,
    pub notes: Option<String>,
    pub updated_at: Option<i64>,
    pub repo_url: Option<String>,
}
