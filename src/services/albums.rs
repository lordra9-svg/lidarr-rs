use std::sync::Arc;

use super::{
    ServiceError, ValidationError, now_rfc3339, validate_choice, validate_date,
    validate_string_list, validate_uuid,
};
use crate::models::Album;
use crate::repositories::{
    AlbumChanges, AlbumRepository, ArtistRepository, NewAlbum, RepositoryError,
};

pub const DEFAULT_ALBUM_TYPE: &str = "Album";
const ALBUM_TYPES: &[&str] = &["Album", "Single", "EP", "Broadcast", "Other"];

pub struct CreateAlbumInput {
    pub artist_id: i64,
    pub foreign_album_id: String,
    pub title: String,
    pub album_type: Option<String>,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
}

pub struct UpdateAlbumInput {
    pub artist_id: Option<i64>,
    pub title: Option<String>,
    pub album_type: Option<String>,
    pub release_date: Option<String>,
    pub overview: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
}

pub struct AlbumService {
    repository: Arc<dyn AlbumRepository>,
    artists: Arc<dyn ArtistRepository>,
}

impl AlbumService {
    pub fn new(repository: Arc<dyn AlbumRepository>, artists: Arc<dyn ArtistRepository>) -> Self {
        Self {
            repository,
            artists,
        }
    }

    pub async fn list(&self, artist_id: Option<i64>) -> Result<Vec<Album>, ServiceError> {
        let albums = self.repository.list().await?;
        Ok(match artist_id {
            Some(artist_id) => albums
                .into_iter()
                .filter(|album| album.artist_id == artist_id)
                .collect(),
            None => albums,
        })
    }

    pub async fn get(&self, id: i64) -> Result<Album, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("album {id}")))
    }

    pub async fn create(&self, input: CreateAlbumInput) -> Result<Album, ServiceError> {
        let mut errors = Vec::new();

        if input.artist_id <= 0 {
            errors.push(
                ValidationError::new("artistId", "ArtistId must be greater than 0")
                    .with_attempted(input.artist_id),
            );
        } else if self.artists.get(input.artist_id).await?.is_none() {
            errors.push(
                ValidationError::new("artistId", "Artist was not found")
                    .with_attempted(input.artist_id),
            );
        }

        let foreign_album_id =
            match validate_uuid("foreignAlbumId", "ForeignAlbumId", &input.foreign_album_id) {
                Ok(value) => {
                    if self.repository.get_by_foreign_id(&value).await?.is_some() {
                        errors.push(
                            ValidationError::new(
                                "foreignAlbumId",
                                "This album has already been added to Lidarr",
                            )
                            .with_attempted(input.foreign_album_id.trim()),
                        );
                    }
                    Some(value)
                }
                Err(error) => {
                    errors.push(error);
                    None
                }
            };

        let title = input.title.trim();
        if title.is_empty() {
            errors.push(ValidationError::new("title", "Title is required"));
        }

        let album_type = match validate_choice(
            "albumType",
            "AlbumType",
            ALBUM_TYPES,
            input.album_type.as_deref().unwrap_or(DEFAULT_ALBUM_TYPE),
        ) {
            Ok(value) => value,
            Err(error) => {
                errors.push(error);
                DEFAULT_ALBUM_TYPE.to_string()
            }
        };
        let release_date = match input.release_date.as_deref().map(str::trim) {
            Some("") | None => None,
            Some(value) => match validate_date("releaseDate", "ReleaseDate", value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
        };
        let genres = match validate_string_list(
            "genres",
            "Genres",
            input.genres.as_deref().unwrap_or(&[]),
        ) {
            Ok(value) => value,
            Err(error) => {
                errors.push(error);
                Vec::new()
            }
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let foreign_album_id = foreign_album_id.unwrap_or_default();
        let now = now_rfc3339();
        let album = NewAlbum {
            artist_id: input.artist_id,
            foreign_album_id: foreign_album_id.clone(),
            title: title.to_string(),
            sort_title: sort_title(title),
            album_type,
            release_date,
            overview: input.overview,
            genres,
            monitored: input.monitored.unwrap_or(true),
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        match self.repository.create(album).await {
            Ok(album) => Ok(album),
            Err(RepositoryError::Conflict) => Err(ServiceError::Validation(vec![
                ValidationError::new(
                    "foreignAlbumId",
                    "This album has already been added to Lidarr",
                )
                .with_attempted(foreign_album_id),
            ])),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn update(&self, id: i64, input: UpdateAlbumInput) -> Result<Album, ServiceError> {
        let _existing = self.get(id).await?;
        let UpdateAlbumInput {
            artist_id,
            title,
            album_type,
            release_date,
            overview,
            genres,
            monitored,
        } = input;
        let mut errors = Vec::new();

        let artist_id = match artist_id {
            Some(artist_id) if artist_id <= 0 => {
                errors.push(
                    ValidationError::new("artistId", "ArtistId must be greater than 0")
                        .with_attempted(artist_id),
                );
                None
            }
            Some(artist_id) => {
                if self.artists.get(artist_id).await?.is_none() {
                    errors.push(
                        ValidationError::new("artistId", "Artist was not found")
                            .with_attempted(artist_id),
                    );
                    None
                } else {
                    Some(artist_id)
                }
            }
            None => None,
        };
        let title = match title {
            Some(title) => {
                let title = title.trim();
                if title.is_empty() {
                    errors.push(ValidationError::new("title", "Title is required"));
                    None
                } else {
                    Some(title.to_string())
                }
            }
            None => None,
        };
        let sort_title = title.as_deref().map(sort_title);
        let album_type = match album_type {
            Some(value) => match validate_choice("albumType", "AlbumType", ALBUM_TYPES, &value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };
        let release_date = match release_date {
            Some(value) => match validate_date("releaseDate", "ReleaseDate", &value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };
        let genres = match genres {
            Some(genres) => match validate_string_list("genres", "Genres", &genres) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let changes = AlbumChanges {
            artist_id,
            title,
            sort_title,
            album_type,
            release_date,
            overview,
            genres,
            monitored,
            updated_at: now_rfc3339(),
        };

        self.repository
            .update(id, changes)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("album {id}")))
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("album {id}")));
        }

        Ok(())
    }
}

pub(crate) fn sort_title(title: &str) -> String {
    let lower = title.trim().to_lowercase();

    for article in ["the ", "a ", "an "] {
        if let Some(rest) = lower.strip_prefix(article) {
            let rest = rest.trim();
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
    }

    lower
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_title_strips_leading_articles() {
        assert_eq!(sort_title("The Wall"), "wall");
        assert_eq!(sort_title("A Hard Day's Night"), "hard day's night");
        assert_eq!(sort_title("OK Computer"), "ok computer");
    }
}
