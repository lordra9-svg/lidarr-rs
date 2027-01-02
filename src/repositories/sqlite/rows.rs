use sqlx::FromRow;

use crate::models::{Album, Artist, Indexer};

#[derive(FromRow)]
pub struct UserRow {
    pub id: i64,
    pub identifier: String,
    pub username: String,
    pub password_hash: String,
}

#[derive(FromRow)]
pub struct ArtistRow {
    pub id: i64,
    pub foreign_artist_id: String,
    pub artist_name: String,
    pub sort_name: String,
    pub artist_type: String,
    pub status: String,
    pub ended: bool,
    pub overview: Option<String>,
    pub disambiguation: Option<String>,
    pub genres: String,
    pub monitored: bool,
    pub quality_profile_id: i64,
    pub metadata_profile_id: i64,
    pub root_folder_path: Option<String>,
    pub path: Option<String>,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ArtistRow> for Artist {
    fn from(row: ArtistRow) -> Self {
        Self {
            id: row.id,
            foreign_artist_id: row.foreign_artist_id,
            artist_name: row.artist_name,
            sort_name: row.sort_name,
            artist_type: row.artist_type,
            status: row.status,
            ended: row.ended,
            overview: row.overview,
            disambiguation: row.disambiguation,
            genres: serde_json::from_str(&row.genres).unwrap_or_default(),
            monitored: row.monitored,
            quality_profile_id: row.quality_profile_id,
            metadata_profile_id: row.metadata_profile_id,
            root_folder_path: row.root_folder_path,
            path: row.path,
            added: row.added,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(FromRow)]
pub struct IndexerRow {
    pub id: i64,
    pub name: String,
    pub implementation: String,
    pub config_contract: String,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub priority: i64,
    pub download_client_id: i64,
    pub tags: String,
    pub fields: String,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<IndexerRow> for Indexer {
    fn from(row: IndexerRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            implementation: row.implementation,
            config_contract: row.config_contract,
            enable_rss: row.enable_rss,
            enable_automatic_search: row.enable_automatic_search,
            enable_interactive_search: row.enable_interactive_search,
            priority: row.priority,
            download_client_id: row.download_client_id,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            fields: serde_json::from_str(&row.fields).unwrap_or_default(),
            added: row.added,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(FromRow)]
pub struct AlbumRow {
    pub id: i64,
    pub artist_id: i64,
    pub foreign_album_id: String,
    pub title: String,
    pub sort_title: String,
    pub album_type: String,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub genres: String,
    pub monitored: bool,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<AlbumRow> for Album {
    fn from(row: AlbumRow) -> Self {
        Self {
            id: row.id,
            artist_id: row.artist_id,
            foreign_album_id: row.foreign_album_id,
            title: row.title,
            sort_title: row.sort_title,
            album_type: row.album_type,
            release_date: row.release_date,
            overview: row.overview,
            genres: serde_json::from_str(&row.genres).unwrap_or_default(),
            monitored: row.monitored,
            added: row.added,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
