use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub id: i64,
    pub foreign_artist_id: String,
    pub artist_name: String,
    pub sort_name: String,
    pub artist_type: String,
    pub status: String,
    pub ended: bool,
    pub overview: Option<String>,
    pub disambiguation: Option<String>,
    pub genres: Vec<String>,
    pub monitored: bool,
    pub quality_profile_id: i64,
    pub metadata_profile_id: i64,
    pub root_folder_path: Option<String>,
    pub path: Option<String>,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IndexerField {
    pub order: i64,
    pub name: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Indexer {
    pub id: i64,
    pub name: String,
    pub implementation: String,
    pub config_contract: String,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub priority: i64,
    pub download_client_id: i64,
    pub tags: Vec<i64>,
    pub fields: Vec<IndexerField>,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: i64,
    pub artist_id: i64,
    pub foreign_album_id: String,
    pub title: String,
    pub sort_title: String,
    pub album_type: String,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub genres: Vec<String>,
    pub monitored: bool,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemResource {
    pub app_name: &'static str,
    pub instance_name: &'static str,
    pub version: &'static str,
    pub build_time: String,
    pub is_debug: bool,
    pub is_production: bool,
    pub is_admin: bool,
    pub is_user_interactive: bool,
    pub startup_path: String,
    pub app_data: String,
    pub os_name: &'static str,
    pub os_version: String,
    pub is_net_core: bool,
    pub is_linux: bool,
    pub is_osx: bool,
    pub is_windows: bool,
    pub is_docker: bool,
    pub is_containerized: bool,
    pub mode: &'static str,
    pub branch: &'static str,
    pub database_type: &'static str,
    pub database_version: &'static str,
    pub authentication: &'static str,
    pub migration_version: i32,
    pub url_base: &'static str,
    pub runtime_version: &'static str,
    pub runtime_name: &'static str,
    pub start_time: String,
    pub package_version: &'static str,
    pub package_author: &'static str,
    pub package_update_mechanism: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_update_mechanism_message: Option<String>,
}
