pub mod album_resource;
pub mod albums;
pub mod artist_resource;
pub mod artists;
pub mod auth;
pub mod dto;
pub mod indexer_resource;
pub mod indexers;
pub mod queue;
pub mod system;

use axum::Router;
use axum::routing::{get, post};

use crate::AppState;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/auth/status", get(auth::status))
        .route("/auth/setup", post(auth::setup))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
}

pub fn protected_router() -> Router<AppState> {
    Router::new()
        .route("/auth/me", get(auth::me))
        .route("/system/status", get(system::status))
        .route("/artist", get(artists::list).post(artists::create))
        .route(
            "/artist/{id}",
            get(artists::get)
                .put(artists::update)
                .delete(artists::delete),
        )
        .route("/album", get(albums::list).post(albums::create))
        .route(
            "/album/{id}",
            get(albums::get).put(albums::update).delete(albums::delete),
        )
        .route("/indexer", get(indexers::list).post(indexers::create))
        .route("/indexer/schema", get(indexers::schema))
        .route("/indexer/test", post(indexers::test))
        .route(
            "/indexer/{id}",
            get(indexers::get)
                .put(indexers::update)
                .delete(indexers::delete),
        )
        .route("/queue", get(queue::list))
}
