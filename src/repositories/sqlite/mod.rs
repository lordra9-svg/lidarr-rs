mod albums;
mod artists;
mod auth;
mod rows;

pub use albums::SqliteAlbumRepository;
pub use artists::SqliteArtistRepository;
pub use auth::SqliteAuthRepository;

use crate::repositories::RepositoryError;

pub(crate) fn map_sqlx(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::RowNotFound => RepositoryError::NotFound,
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            RepositoryError::Conflict
        }
        _ => RepositoryError::Internal(error.into()),
    }
}
