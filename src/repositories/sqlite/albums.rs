use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::AlbumRow;
use crate::models::Album;
use crate::repositories::{AlbumChanges, AlbumRepository, NewAlbum, RepositoryError};

pub struct SqliteAlbumRepository {
    pool: SqlitePool,
}

impl SqliteAlbumRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AlbumRepository for SqliteAlbumRepository {
    async fn list(&self) -> Result<Vec<Album>, RepositoryError> {
        let rows = sqlx::query_as::<_, AlbumRow>(
            "SELECT id, artist_id, foreign_album_id, title, sort_title, album_type, release_date, overview, genres, monitored, added, created_at, updated_at FROM albums ORDER BY sort_title COLLATE NOCASE, title COLLATE NOCASE",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows.into_iter().map(Album::from).collect())
    }

    async fn get(&self, id: i64) -> Result<Option<Album>, RepositoryError> {
        let row = sqlx::query_as::<_, AlbumRow>(
            "SELECT id, artist_id, foreign_album_id, title, sort_title, album_type, release_date, overview, genres, monitored, added, created_at, updated_at FROM albums WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Album::from))
    }

    async fn get_by_foreign_id(
        &self,
        foreign_album_id: &str,
    ) -> Result<Option<Album>, RepositoryError> {
        let row = sqlx::query_as::<_, AlbumRow>(
            "SELECT id, artist_id, foreign_album_id, title, sort_title, album_type, release_date, overview, genres, monitored, added, created_at, updated_at FROM albums WHERE foreign_album_id = ?",
        )
        .bind(foreign_album_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Album::from))
    }

    async fn create(&self, album: NewAlbum) -> Result<Album, RepositoryError> {
        let genres = serde_json::to_string(&album.genres).unwrap_or_else(|_| "[]".to_string());
        let row = sqlx::query_as::<_, AlbumRow>(
            "INSERT INTO albums (artist_id, foreign_album_id, title, sort_title, album_type, release_date, overview, genres, monitored, added, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING id, artist_id, foreign_album_id, title, sort_title, album_type, release_date, overview, genres, monitored, added, created_at, updated_at",
        )
        .bind(album.artist_id)
        .bind(album.foreign_album_id)
        .bind(album.title)
        .bind(album.sort_title)
        .bind(album.album_type)
        .bind(album.release_date)
        .bind(album.overview)
        .bind(genres)
        .bind(album.monitored)
        .bind(album.added)
        .bind(album.created_at)
        .bind(album.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: i64,
        changes: AlbumChanges,
    ) -> Result<Option<Album>, RepositoryError> {
        let genres = changes
            .genres
            .as_ref()
            .map(|genres| serde_json::to_string(genres).unwrap_or_else(|_| "[]".to_string()));
        let row = sqlx::query_as::<_, AlbumRow>(
            "UPDATE albums
             SET artist_id = COALESCE(?, artist_id),
                 title = COALESCE(?, title),
                 sort_title = COALESCE(?, sort_title),
                 album_type = COALESCE(?, album_type),
                 release_date = COALESCE(?, release_date),
                 overview = COALESCE(?, overview),
                 genres = COALESCE(?, genres),
                 monitored = COALESCE(?, monitored),
                 updated_at = ?
             WHERE id = ?
             RETURNING id, artist_id, foreign_album_id, title, sort_title, album_type, release_date, overview, genres, monitored, added, created_at, updated_at",
        )
        .bind(changes.artist_id)
        .bind(changes.title)
        .bind(changes.sort_title)
        .bind(changes.album_type)
        .bind(changes.release_date)
        .bind(changes.overview)
        .bind(genres)
        .bind(changes.monitored)
        .bind(changes.updated_at)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Album::from))
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM albums WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(result.rows_affected() > 0)
    }
}
