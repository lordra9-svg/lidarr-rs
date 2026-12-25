use serde::Serialize;
use serde_json::Value;

use crate::models::Artist;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistResource {
    pub id: i64,
    pub foreign_artist_id: String,
    pub artist_name: String,
    pub sort_name: String,
    pub artist_type: String,
    pub status: String,
    pub ended: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disambiguation: Option<String>,
    pub images: Vec<Value>,
    pub genres: Vec<String>,
    pub monitored: bool,
    pub quality_profile_id: i64,
    pub metadata_profile_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_folder_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub added: String,
}

impl ArtistResource {
    pub fn from_artist(artist: &Artist) -> Self {
        Self {
            id: artist.id,
            foreign_artist_id: artist.foreign_artist_id.clone(),
            artist_name: artist.artist_name.clone(),
            sort_name: artist.sort_name.clone(),
            artist_type: artist.artist_type.clone(),
            status: artist.status.clone(),
            ended: artist.ended,
            overview: artist.overview.clone(),
            disambiguation: artist.disambiguation.clone(),
            images: Vec::new(),
            genres: artist.genres.clone(),
            monitored: artist.monitored,
            quality_profile_id: artist.quality_profile_id,
            metadata_profile_id: artist.metadata_profile_id,
            root_folder_path: artist.root_folder_path.clone(),
            path: artist.path.clone(),
            added: artist.added.clone(),
        }
    }
}
