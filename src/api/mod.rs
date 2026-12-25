pub mod album_resource;
pub mod albums;
pub mod artist_resource;
pub mod artists;
pub mod auth;
pub mod dto;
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
        .route("/queue", get(queue::list))
}
