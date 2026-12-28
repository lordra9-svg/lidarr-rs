use std::sync::Arc;

use sqlx::SqlitePool;
use time::OffsetDateTime;

use crate::repositories::auth::AuthRepository;
use crate::repositories::sqlite::{
    SqliteAlbumRepository, SqliteArtistRepository, SqliteAuthRepository, SqliteIndexerRepository,
};
use crate::repositories::{AlbumRepository, ArtistRepository, IndexerRepository};
use crate::services::{AlbumService, ArtistService, AuthService, IndexerService};
use crate::state::AppState;

pub async fn sqlite_state(
    pool: SqlitePool,
    api_key: Option<String>,
    secure_cookies: bool,
) -> AppState {
    let migration_version =
        sqlx::query_scalar::<_, i64>("SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await
            .unwrap_or(0) as i32;
    let artist_repository: Arc<dyn ArtistRepository> =
        Arc::new(SqliteArtistRepository::new(pool.clone()));
    let album_repository: Arc<dyn AlbumRepository> =
        Arc::new(SqliteAlbumRepository::new(pool.clone()));
    let indexer_repository: Arc<dyn IndexerRepository> =
        Arc::new(SqliteIndexerRepository::new(pool.clone()));
    let auth_repository: Arc<dyn AuthRepository> = Arc::new(SqliteAuthRepository::new(pool));

    let artists = Arc::new(ArtistService::new(artist_repository.clone()));
    let albums = Arc::new(AlbumService::new(album_repository, artist_repository));
    let indexers = Arc::new(IndexerService::new(indexer_repository));
    let auth = Arc::new(AuthService::new(auth_repository, api_key, secure_cookies));

    AppState::new(
        artists,
        albums,
        indexers,
        auth,
        OffsetDateTime::now_utc(),
        migration_version,
    )
}
