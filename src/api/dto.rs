use serde::Deserialize;
use serde_json::Value;

use crate::services::albums::{CreateAlbumInput, UpdateAlbumInput};
use crate::services::artists::{CreateArtistInput, UpdateArtistInput};
use crate::services::indexers::IndexerInputData;

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ArtistInput {
    pub id: Option<i64>,
    pub foreign_artist_id: Option<String>,
    pub artist_name: Option<String>,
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
}

impl ArtistInput {
    pub fn into_create(self) -> CreateArtistInput {
        CreateArtistInput {
            foreign_artist_id: self.foreign_artist_id.unwrap_or_default(),
            artist_name: self.artist_name.unwrap_or_default(),
            artist_type: self.artist_type,
            status: self.status,
            ended: self.ended,
            overview: self.overview,
            disambiguation: self.disambiguation,
            genres: self.genres,
            monitored: self.monitored,
            quality_profile_id: self.quality_profile_id,
            metadata_profile_id: self.metadata_profile_id,
            root_folder_path: self.root_folder_path,
            path: self.path,
        }
    }

    pub fn into_update(self) -> UpdateArtistInput {
        UpdateArtistInput {
            artist_name: self.artist_name,
            artist_type: self.artist_type,
            status: self.status,
            ended: self.ended,
            overview: self.overview,
            disambiguation: self.disambiguation,
            genres: self.genres,
            monitored: self.monitored,
            quality_profile_id: self.quality_profile_id,
            metadata_profile_id: self.metadata_profile_id,
            root_folder_path: self.root_folder_path,
            path: self.path,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListArtistsQuery {
    pub foreign_artist_id: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AlbumInput {
    pub id: Option<i64>,
    pub artist_id: Option<i64>,
    pub foreign_album_id: Option<String>,
    pub title: Option<String>,
    pub album_type: Option<String>,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
}

impl AlbumInput {
    pub fn into_create(self) -> CreateAlbumInput {
        CreateAlbumInput {
            artist_id: self.artist_id.unwrap_or(0),
            foreign_album_id: self.foreign_album_id.unwrap_or_default(),
            title: self.title.unwrap_or_default(),
            album_type: self.album_type,
            release_date: self.release_date,
            overview: self.overview,
            genres: self.genres,
            monitored: self.monitored,
        }
    }

    pub fn into_update(self) -> UpdateAlbumInput {
        UpdateAlbumInput {
            artist_id: self.artist_id,
            title: self.title,
            album_type: self.album_type,
            release_date: self.release_date,
            overview: self.overview,
            genres: self.genres,
            monitored: self.monitored,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAlbumsQuery {
    pub artist_id: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexerInput {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i64>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<Vec<Value>>,
}

impl IndexerInput {
    pub fn into_service_input(self) -> IndexerInputData {
        IndexerInputData {
            id: self.id,
            name: self.name,
            implementation: self.implementation,
            config_contract: self.config_contract,
            enable_rss: self.enable_rss,
            enable_automatic_search: self.enable_automatic_search,
            enable_interactive_search: self.enable_interactive_search,
            priority: self.priority,
            download_client_id: self.download_client_id,
            tags: self.tags,
            fields: self.fields,
        }
    }
}
