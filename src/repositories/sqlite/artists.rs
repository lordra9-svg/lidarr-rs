use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::ArtistRow;
use crate::models::Artist;
use crate::repositories::{ArtistChanges, ArtistRepository, NewArtist, RepositoryError};

pub struct SqliteArtistRepository {
    pool: SqlitePool,
}

impl SqliteArtistRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ArtistRepository for SqliteArtistRepository {
    async fn list(&self) -> Result<Vec<Artist>, RepositoryError> {
        let rows = sqlx::query_as::<_, ArtistRow>(
            "SELECT id, foreign_artist_id, artist_name, sort_name, artist_type, status, ended, overview, disambiguation, genres, monitored, quality_profile_id, metadata_profile_id, root_folder_path, path, added, created_at, updated_at FROM artists ORDER BY sort_name COLLATE NOCASE, artist_name COLLATE NOCASE",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows.into_iter().map(Artist::from).collect())
    }

    async fn get(&self, id: i64) -> Result<Option<Artist>, RepositoryError> {
        let row = sqlx::query_as::<_, ArtistRow>(
            "SELECT id, foreign_artist_id, artist_name, sort_name, artist_type, status, ended, overview, disambiguation, genres, monitored, quality_profile_id, metadata_profile_id, root_folder_path, path, added, created_at, updated_at FROM artists WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Artist::from))
    }

    async fn get_by_foreign_id(
        &self,
        foreign_artist_id: &str,
    ) -> Result<Option<Artist>, RepositoryError> {
        let row = sqlx::query_as::<_, ArtistRow>(
            "SELECT id, foreign_artist_id, artist_name, sort_name, artist_type, status, ended, overview, disambiguation, genres, monitored, quality_profile_id, metadata_profile_id, root_folder_path, path, added, created_at, updated_at FROM artists WHERE foreign_artist_id = ?",
        )
        .bind(foreign_artist_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Artist::from))
    }

    async fn create(&self, artist: NewArtist) -> Result<Artist, RepositoryError> {
        let genres = serde_json::to_string(&artist.genres).unwrap_or_else(|_| "[]".to_string());
        let row = sqlx::query_as::<_, ArtistRow>(
            "INSERT INTO artists (foreign_artist_id, artist_name, sort_name, artist_type, status, ended, overview, disambiguation, genres, monitored, quality_profile_id, metadata_profile_id, root_folder_path, path, added, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING id, foreign_artist_id, artist_name, sort_name, artist_type, status, ended, overview, disambiguation, genres, monitored, quality_profile_id, metadata_profile_id, root_folder_path, path, added, created_at, updated_at",
        )
        .bind(artist.foreign_artist_id)
        .bind(artist.artist_name)
        .bind(artist.sort_name)
        .bind(artist.artist_type)
        .bind(artist.status)
        .bind(artist.ended)
        .bind(artist.overview)
        .bind(artist.disambiguation)
        .bind(genres)
        .bind(artist.monitored)
        .bind(artist.quality_profile_id)
        .bind(artist.metadata_profile_id)
        .bind(artist.root_folder_path)
        .bind(artist.path)
        .bind(artist.added)
        .bind(artist.created_at)
        .bind(artist.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: i64,
        changes: ArtistChanges,
    ) -> Result<Option<Artist>, RepositoryError> {
        let genres = changes
            .genres
            .as_ref()
            .map(|genres| serde_json::to_string(genres).unwrap_or_else(|_| "[]".to_string()));
        let row = sqlx::query_as::<_, ArtistRow>(
            "UPDATE artists
             SET artist_name = COALESCE(?, artist_name),
                 sort_name = COALESCE(?, sort_name),
                 artist_type = COALESCE(?, artist_type),
                 status = COALESCE(?, status),
                 ended = COALESCE(?, ended),
                 overview = COALESCE(?, overview),
                 disambiguation = COALESCE(?, disambiguation),
                 genres = COALESCE(?, genres),
                 monitored = COALESCE(?, monitored),
                 quality_profile_id = COALESCE(?, quality_profile_id),
                 metadata_profile_id = COALESCE(?, metadata_profile_id),
                 root_folder_path = COALESCE(?, root_folder_path),
                 path = COALESCE(?, path),
                 updated_at = ?
             WHERE id = ?
             RETURNING id, foreign_artist_id, artist_name, sort_name, artist_type, status, ended, overview, disambiguation, genres, monitored, quality_profile_id, metadata_profile_id, root_folder_path, path, added, created_at, updated_at",
        )
        .bind(changes.artist_name)
        .bind(changes.sort_name)
        .bind(changes.artist_type)
        .bind(changes.status)
        .bind(changes.ended)
        .bind(changes.overview)
        .bind(changes.disambiguation)
        .bind(genres)
        .bind(changes.monitored)
        .bind(changes.quality_profile_id)
        .bind(changes.metadata_profile_id)
        .bind(changes.root_folder_path)
        .bind(changes.path)
        .bind(changes.updated_at)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Artist::from))
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM artists WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(result.rows_affected() > 0)
    }
}
