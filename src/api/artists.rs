use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};

use crate::AppState;
use crate::api::artist_resource::ArtistResource;
use crate::api::dto::{ArtistInput, ListArtistsQuery};
use crate::error::ApiError;

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListArtistsQuery>,
) -> Result<Json<Vec<ArtistResource>>, ApiError> {
    let artists = state
        .artists
        .list(query.foreign_artist_id.as_deref())
        .await?;
    let resources = artists.iter().map(ArtistResource::from_artist).collect();

    Ok(Json(resources))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<ArtistResource>, ApiError> {
    let artist = state.artists.get(id).await?;

    Ok(Json(ArtistResource::from_artist(&artist)))
}

#[allow(clippy::type_complexity)]
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<ArtistInput>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<ArtistResource>,
    ),
    ApiError,
> {
    let artist = state.artists.create(input.into_create()).await?;
    let location = format!("/api/v1/artist/{}", artist.id);

    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(ArtistResource::from_artist(&artist)),
    ))
}

#[allow(clippy::type_complexity)]
pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<ArtistInput>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<ArtistResource>,
    ),
    ApiError,
> {
    let artist = state.artists.update(id, input.into_update()).await?;
    let location = format!("/api/v1/artist/{}", artist.id);

    Ok((
        StatusCode::ACCEPTED,
        [(header::LOCATION, location)],
        Json(ArtistResource::from_artist(&artist)),
    ))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    state.artists.delete(id).await?;

    Ok(StatusCode::OK)
}
