use serde::Serialize;
use serde_json::Value;

use crate::models::Album;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumResource {
    pub id: i64,
    pub artist_id: i64,
    pub foreign_album_id: String,
    pub title: String,
    pub sort_title: String,
    pub album_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    pub images: Vec<Value>,
    pub genres: Vec<String>,
    pub monitored: bool,
    pub added: String,
}

impl AlbumResource {
    pub fn from_album(album: &Album) -> Self {
        Self {
            id: album.id,
            artist_id: album.artist_id,
            foreign_album_id: album.foreign_album_id.clone(),
            title: album.title.clone(),
            sort_title: album.sort_title.clone(),
            album_type: album.album_type.clone(),
            release_date: album.release_date.clone(),
            overview: album.overview.clone(),
            images: Vec::new(),
            genres: album.genres.clone(),
            monitored: album.monitored,
            added: album.added.clone(),
        }
    }
}
