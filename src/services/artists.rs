use std::sync::Arc;

use super::{
    ServiceError, ValidationError, now_rfc3339, validate_choice, validate_string_list,
    validate_uuid,
};
use crate::models::Artist;
use crate::repositories::{ArtistChanges, ArtistRepository, NewArtist, RepositoryError};

pub const DEFAULT_ARTIST_TYPE: &str = "Person";
pub const DEFAULT_STATUS: &str = "continuing";
const ARTIST_TYPES: &[&str] = &["Person", "Group", "Other"];
const ARTIST_STATUSES: &[&str] = &["continuing", "ended", "deleted"];

pub struct CreateArtistInput {
    pub foreign_artist_id: String,
    pub artist_name: String,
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

pub struct UpdateArtistInput {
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

pub struct ArtistService {
    repository: Arc<dyn ArtistRepository>,
}

impl ArtistService {
    pub fn new(repository: Arc<dyn ArtistRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self, foreign_artist_id: Option<&str>) -> Result<Vec<Artist>, ServiceError> {
        if let Some(foreign_artist_id) = foreign_artist_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return Ok(self
                .repository
                .get_by_foreign_id(foreign_artist_id)
                .await?
                .into_iter()
                .collect());
        }

        Ok(self.repository.list().await?)
    }

    pub async fn get(&self, id: i64) -> Result<Artist, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("artist {id}")))
    }

    pub async fn create(&self, input: CreateArtistInput) -> Result<Artist, ServiceError> {
        let mut errors = Vec::new();

        let foreign_artist_id = match validate_uuid(
            "foreignArtistId",
            "ForeignArtistId",
            &input.foreign_artist_id,
        ) {
            Ok(value) => {
                if self.repository.get_by_foreign_id(&value).await?.is_some() {
                    errors.push(
                        ValidationError::new(
                            "foreignArtistId",
                            "This artist has already been added to Lidarr",
                        )
                        .with_attempted(input.foreign_artist_id.trim()),
                    );
                }
                Some(value)
            }
            Err(error) => {
                errors.push(error);
                None
            }
        };

        let artist_name = input.artist_name.trim();
        if artist_name.is_empty() {
            errors.push(ValidationError::new("artistName", "ArtistName is required"));
        }

        let artist_type = match validate_choice(
            "artistType",
            "ArtistType",
            ARTIST_TYPES,
            input.artist_type.as_deref().unwrap_or(DEFAULT_ARTIST_TYPE),
        ) {
            Ok(value) => value,
            Err(error) => {
                errors.push(error);
                DEFAULT_ARTIST_TYPE.to_string()
            }
        };
        let status = match validate_choice(
            "status",
            "Status",
            ARTIST_STATUSES,
            input.status.as_deref().unwrap_or(DEFAULT_STATUS),
        ) {
            Ok(value) => value,
            Err(error) => {
                errors.push(error);
                DEFAULT_STATUS.to_string()
            }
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
        let quality_profile_id = input.quality_profile_id.unwrap_or(1);
        if quality_profile_id <= 0 {
            errors.push(
                ValidationError::new(
                    "qualityProfileId",
                    "QualityProfileId must be greater than 0",
                )
                .with_attempted(quality_profile_id),
            );
        }
        let metadata_profile_id = input.metadata_profile_id.unwrap_or(1);
        if metadata_profile_id <= 0 {
            errors.push(
                ValidationError::new(
                    "metadataProfileId",
                    "MetadataProfileId must be greater than 0",
                )
                .with_attempted(metadata_profile_id),
            );
        }

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let foreign_artist_id = foreign_artist_id.unwrap_or_default();
        let now = now_rfc3339();
        let artist = NewArtist {
            foreign_artist_id: foreign_artist_id.clone(),
            artist_name: artist_name.to_string(),
            sort_name: sort_name(artist_name),
            artist_type,
            status,
            ended: input.ended.unwrap_or(false),
            overview: input.overview,
            disambiguation: input.disambiguation,
            genres,
            monitored: input.monitored.unwrap_or(true),
            quality_profile_id,
            metadata_profile_id,
            root_folder_path: input.root_folder_path,
            path: input.path,
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        match self.repository.create(artist).await {
            Ok(artist) => Ok(artist),
            Err(RepositoryError::Conflict) => Err(ServiceError::Validation(vec![
                ValidationError::new(
                    "foreignArtistId",
                    "This artist has already been added to Lidarr",
                )
                .with_attempted(foreign_artist_id),
            ])),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn update(&self, id: i64, input: UpdateArtistInput) -> Result<Artist, ServiceError> {
        let _existing = self.get(id).await?;
        let UpdateArtistInput {
            artist_name,
            artist_type,
            status,
            ended,
            overview,
            disambiguation,
            genres,
            monitored,
            quality_profile_id,
            metadata_profile_id,
            root_folder_path,
            path,
        } = input;
        let mut errors = Vec::new();

        let artist_name = match artist_name {
            Some(name) => {
                let name = name.trim();
                if name.is_empty() {
                    errors.push(ValidationError::new("artistName", "ArtistName is required"));
                    None
                } else {
                    Some(name.to_string())
                }
            }
            None => None,
        };
        let sort_name = artist_name.as_deref().map(sort_name);
        let artist_type = match artist_type {
            Some(value) => {
                match validate_choice("artistType", "ArtistType", ARTIST_TYPES, &value) {
                    Ok(value) => Some(value),
                    Err(error) => {
                        errors.push(error);
                        None
                    }
                }
            }
            None => None,
        };
        let status = match status {
            Some(value) => match validate_choice("status", "Status", ARTIST_STATUSES, &value) {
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
        let quality_profile_id = match quality_profile_id {
            Some(value) if value <= 0 => {
                errors.push(
                    ValidationError::new(
                        "qualityProfileId",
                        "QualityProfileId must be greater than 0",
                    )
                    .with_attempted(value),
                );
                None
            }
            other => other,
        };
        let metadata_profile_id = match metadata_profile_id {
            Some(value) if value <= 0 => {
                errors.push(
                    ValidationError::new(
                        "metadataProfileId",
                        "MetadataProfileId must be greater than 0",
                    )
                    .with_attempted(value),
                );
                None
            }
            other => other,
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let changes = ArtistChanges {
            artist_name,
            sort_name,
            artist_type,
            status,
            ended,
            overview,
            disambiguation,
            genres,
            monitored,
            quality_profile_id,
            metadata_profile_id,
            root_folder_path,
            path,
            updated_at: now_rfc3339(),
        };

        self.repository
            .update(id, changes)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("artist {id}")))
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("artist {id}")));
        }

        Ok(())
    }
}

pub(crate) fn sort_name(name: &str) -> String {
    let lower = name.trim().to_lowercase();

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
    fn sort_name_strips_leading_articles() {
        assert_eq!(sort_name("The Beatles"), "beatles");
        assert_eq!(sort_name("A Band"), "band");
        assert_eq!(sort_name("An Artist"), "artist");
        assert_eq!(sort_name("The"), "the");
        assert_eq!(sort_name("Radiohead"), "radiohead");
    }
}
