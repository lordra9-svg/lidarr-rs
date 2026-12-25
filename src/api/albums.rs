use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};

use crate::AppState;
use crate::api::album_resource::AlbumResource;
use crate::api::dto::{AlbumInput, ListAlbumsQuery};
use crate::error::ApiError;

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListAlbumsQuery>,
) -> Result<Json<Vec<AlbumResource>>, ApiError> {
    let albums = state.albums.list(query.artist_id).await?;
    let resources = albums.iter().map(AlbumResource::from_album).collect();

    Ok(Json(resources))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<AlbumResource>, ApiError> {
    let album = state.albums.get(id).await?;

    Ok(Json(AlbumResource::from_album(&album)))
}

#[allow(clippy::type_complexity)]
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<AlbumInput>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<AlbumResource>,
    ),
    ApiError,
> {
    let album = state.albums.create(input.into_create()).await?;
    let location = format!("/api/v1/album/{}", album.id);

    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(AlbumResource::from_album(&album)),
    ))
}

#[allow(clippy::type_complexity)]
pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<AlbumInput>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<AlbumResource>,
    ),
    ApiError,
> {
    let album = state.albums.update(id, input.into_update()).await?;
    let location = format!("/api/v1/album/{}", album.id);

    Ok((
        StatusCode::ACCEPTED,
        [(header::LOCATION, location)],
        Json(AlbumResource::from_album(&album)),
    ))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    state.albums.delete(id).await?;

    Ok(StatusCode::OK)
}
