use std::sync::Arc;

use time::OffsetDateTime;

use crate::services::{AlbumService, ArtistService, AuthService, IndexerService};

#[derive(Clone)]
pub struct AppState {
    pub artists: Arc<ArtistService>,
    pub albums: Arc<AlbumService>,
    pub indexers: Arc<IndexerService>,
    pub auth: Arc<AuthService>,
    pub started_at: OffsetDateTime,
    pub migration_version: i32,
}

impl AppState {
    pub fn new(
        artists: Arc<ArtistService>,
        albums: Arc<AlbumService>,
        indexers: Arc<IndexerService>,
        auth: Arc<AuthService>,
        started_at: OffsetDateTime,
        migration_version: i32,
    ) -> Self {
        Self {
            artists,
            albums,
            indexers,
            auth,
            started_at,
            migration_version,
        }
    }
}
