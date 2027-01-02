use async_trait::async_trait;

use crate::models::{Album, Artist, Indexer, IndexerField};

pub mod auth;
pub mod sqlite;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("not found")]
    NotFound,
    #[error("conflict")]
    Conflict,
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

pub struct NewArtist {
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

pub struct ArtistChanges {
    pub artist_name: Option<String>,
    pub sort_name: Option<String>,
    pub artist_type: Option<String>,
    pub status: Option<String>,
    pub ended: Option<bool>,
    pub overview: Option<String>,
    pub disambiguation: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub quality_profile_id: Option<i64>,
    pub metadata_profile_id: Option<i64>,
    pub root_folder_path: Option<String>,
    pub path: Option<String>,
    pub updated_at: String,
}

#[async_trait]
pub trait ArtistRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Artist>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Artist>, RepositoryError>;
    async fn get_by_foreign_id(
        &self,
        foreign_artist_id: &str,
    ) -> Result<Option<Artist>, RepositoryError>;
    async fn create(&self, artist: NewArtist) -> Result<Artist, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: ArtistChanges,
    ) -> Result<Option<Artist>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}

pub struct NewAlbum {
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

pub struct AlbumChanges {
    pub artist_id: Option<i64>,
    pub title: Option<String>,
    pub sort_title: Option<String>,
    pub album_type: Option<String>,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub updated_at: String,
}

#[async_trait]
pub trait AlbumRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Album>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Album>, RepositoryError>;
    async fn get_by_foreign_id(
        &self,
        foreign_album_id: &str,
    ) -> Result<Option<Album>, RepositoryError>;
    async fn create(&self, album: NewAlbum) -> Result<Album, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: AlbumChanges,
    ) -> Result<Option<Album>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}

pub struct NewIndexer {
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

pub struct IndexerChanges {
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i64>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<Vec<IndexerField>>,
    pub updated_at: String,
}

#[async_trait]
pub trait IndexerRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Indexer>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Indexer>, RepositoryError>;
    async fn get_by_name(&self, name: &str) -> Result<Option<Indexer>, RepositoryError>;
    async fn create(&self, indexer: NewIndexer) -> Result<Indexer, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: IndexerChanges,
        expected_fields: String,
        expected_updated_at: String,
    ) -> Result<Option<Indexer>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}
