use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use lidarr_rs::bootstrap;
use lidarr_rs::build_app;
use lidarr_rs::db;
use serde_json::Value;
use tower::ServiceExt;

const API_KEY: &str = "test-api-key";
const ARTIST_MBID: &str = "b10bbbfc-cf9e-42e0-be17-e2c3e1d2600d";
const ALBUM_MBID: &str = "b1392450-e666-3926-a536-22c65f834433";

fn authed(builder: axum::http::request::Builder) -> axum::http::request::Builder {
    builder.header("x-api-key", API_KEY)
}

async fn test_app() -> axum::Router {
    let pool = db::connect_memory().await.expect("in-memory database");

    build_app(bootstrap::sqlite_state(pool, Some(API_KEY.to_string()), false).await)
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("response body")
        .to_bytes();

    serde_json::from_slice(&bytes).expect("json response")
}

#[tokio::test]
async fn system_status_matches_lidarr_v1_resource() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/system/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response_json(response).await;
    assert_eq!(body["appName"], "Lidarr");
    assert_eq!(body["instanceName"], "lidarr-rs");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["databaseType"], "sqLite");
    assert_eq!(body["authentication"], "forms");
    assert_eq!(body["mode"], "console");
    assert_eq!(body["runtimeName"], "rust");
    assert_eq!(body["migrationVersion"], 2);
    assert_eq!(body["isLinux"], cfg!(target_os = "linux"));
    assert!(body["startTime"].is_string());
    assert!(body["packageVersion"].is_string());
}

#[tokio::test]
async fn artist_and_album_crud_use_lidarr_v1_shapes() {
    let app = test_app().await;

    let artist_body = format!(
        r#"{{"foreignArtistId":"{ARTIST_MBID}","artistName":"The Beatles","artistType":"Group","genres":["Rock","Rock"],"monitored":true}}"#
    );
    let create_artist = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/artist"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(artist_body.clone()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(create_artist.status(), StatusCode::CREATED);
    let location = create_artist
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    let artist = response_json(create_artist).await;
    assert_eq!(artist["foreignArtistId"], ARTIST_MBID);
    assert_eq!(artist["artistName"], "The Beatles");
    assert_eq!(artist["sortName"], "beatles");
    assert_eq!(artist["artistType"], "Group");
    assert_eq!(artist["status"], "continuing");
    assert_eq!(artist["ended"], false);
    assert_eq!(artist["genres"], serde_json::json!(["Rock"]));
    assert_eq!(artist["monitored"], true);
    assert_eq!(artist["qualityProfileId"], 1);
    assert_eq!(artist["metadataProfileId"], 1);
    let artist_id = artist["id"].as_i64().unwrap();
    assert_eq!(location, format!("/api/v1/artist/{artist_id}"));

    let duplicate_artist = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/artist"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(artist_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(duplicate_artist.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(duplicate_artist).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "foreignArtistId"
            && error["errorMessage"] == "This artist has already been added to Lidarr"
    }));

    let update_artist = app
        .clone()
        .oneshot(
            authed(Request::put(format!("/api/v1/artist/{artist_id}")))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"artistName":"A Band","artistType":"Person","monitored":false,"ended":true,"status":"ended","genres":["Pop"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(update_artist.status(), StatusCode::ACCEPTED);
    let artist = response_json(update_artist).await;
    assert_eq!(artist["artistName"], "A Band");
    assert_eq!(artist["sortName"], "band");
    assert_eq!(artist["artistType"], "Person");
    assert_eq!(artist["monitored"], false);
    assert_eq!(artist["ended"], true);
    assert_eq!(artist["status"], "ended");

    let list_artists = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/artist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_artists.status(), StatusCode::OK);
    assert_eq!(
        response_json(list_artists).await.as_array().unwrap().len(),
        1
    );

    let filter_artists = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/artist?foreignArtistId={ARTIST_MBID}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(filter_artists.status(), StatusCode::OK);
    assert_eq!(
        response_json(filter_artists)
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let album_body = format!(
        r#"{{"artistId":{artist_id},"foreignAlbumId":"{ALBUM_MBID}","title":"Abbey Road","albumType":"Album","releaseDate":"1969-09-26","genres":["Rock"]}}"#
    );
    let create_album = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/album"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(album_body.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_album.status(), StatusCode::CREATED);
    let album_location = create_album
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    let album = response_json(create_album).await;
    assert_eq!(album["artistId"], artist_id);
    assert_eq!(album["foreignAlbumId"], ALBUM_MBID);
    assert_eq!(album["title"], "Abbey Road");
    assert_eq!(album["sortTitle"], "abbey road");
    assert_eq!(album["albumType"], "Album");
    assert_eq!(album["releaseDate"], "1969-09-26");
    assert_eq!(album["genres"], serde_json::json!(["Rock"]));
    assert_eq!(album["monitored"], true);
    let album_id = album["id"].as_i64().unwrap();
    assert_eq!(album_location, format!("/api/v1/album/{album_id}"));

    let duplicate_album = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/album"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(album_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(duplicate_album.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(duplicate_album).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "foreignAlbumId"
            && error["errorMessage"] == "This album has already been added to Lidarr"
    }));

    let update_album = app
        .clone()
        .oneshot(
            authed(Request::put(format!("/api/v1/album/{album_id}")))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"The Wall","albumType":"Single","monitored":false}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(update_album.status(), StatusCode::ACCEPTED);
    let album = response_json(update_album).await;
    assert_eq!(album["title"], "The Wall");
    assert_eq!(album["sortTitle"], "wall");
    assert_eq!(album["albumType"], "Single");
    assert_eq!(album["monitored"], false);

    let list_albums = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/album?artistId={artist_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_albums.status(), StatusCode::OK);
    assert_eq!(
        response_json(list_albums).await.as_array().unwrap().len(),
        1
    );

    let delete_album = app
        .clone()
        .oneshot(
            authed(Request::delete(format!("/api/v1/album/{album_id}")))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete_album.status(), StatusCode::OK);

    let missing_album = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/album/{album_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_album.status(), StatusCode::NOT_FOUND);

    let delete_artist = app
        .clone()
        .oneshot(
            authed(Request::delete(format!("/api/v1/artist/{artist_id}")))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete_artist.status(), StatusCode::OK);

    let missing_artist = app
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/artist/{artist_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_artist.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn artist_and_album_validation_return_lidarr_v1_failure_arrays() {
    let app = test_app().await;
    let artist_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/artist"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"foreignArtistId":"bad","artistName":"  ","artistType":"Band","status":"paused","genres":[""],"qualityProfileId":0,"metadataProfileId":0}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(artist_response.status(), StatusCode::BAD_REQUEST);
    let artist_errors = response_json(artist_response).await;
    let artist_errors = artist_errors.as_array().unwrap();
    for property in [
        "foreignArtistId",
        "artistName",
        "artistType",
        "status",
        "genres",
        "qualityProfileId",
        "metadataProfileId",
    ] {
        assert!(
            artist_errors.iter().any(|error| {
                error["propertyName"] == property
                    && error["errorMessage"].is_string()
                    && error["severity"] == "error"
            }),
            "missing artist validation error for {property}"
        );
    }

    let album_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/album"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"artistId":0,"foreignAlbumId":"bad","title":"  ","albumType":"Mixtape","releaseDate":"1969-99-99"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(album_response.status(), StatusCode::BAD_REQUEST);
    let album_errors = response_json(album_response).await;
    let album_errors = album_errors.as_array().unwrap();
    for property in [
        "artistId",
        "foreignAlbumId",
        "title",
        "albumType",
        "releaseDate",
    ] {
        assert!(
            album_errors.iter().any(|error| {
                error["propertyName"] == property
                    && error["errorMessage"].is_string()
                    && error["severity"] == "error"
            }),
            "missing album validation error for {property}"
        );
    }

    let missing_artist_response = app
        .oneshot(
            authed(Request::post("/api/v1/album"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"artistId":999,"foreignAlbumId":"{ALBUM_MBID}","title":"Album"}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_artist_response.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(missing_artist_response).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "artistId" && error["errorMessage"] == "Artist was not found"
    }));
}

#[tokio::test]
async fn queue_returns_lidarr_v1_paging_envelope() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/queue")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["page"], 1);
    assert_eq!(body["pageSize"], 10);
    assert_eq!(body["totalRecords"], 0);
    assert_eq!(body["records"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn auth_setup_login_and_protected_routes() {
    let app = test_app().await;

    let status_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(status_response.status(), StatusCode::OK);
    assert_eq!(response_json(status_response).await["setupRequired"], true);

    let unauthorized = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/artist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

    let setup_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"admin","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(setup_response.status(), StatusCode::CREATED);
    let cookie = setup_response
        .headers()
        .get(header::SET_COOKIE)
        .expect("session cookie")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    assert_eq!(response_json(setup_response).await["username"], "admin");

    let me_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(me_response.status(), StatusCode::OK);
    assert_eq!(response_json(me_response).await["username"], "admin");

    let artist_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/artist")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(artist_response.status(), StatusCode::OK);

    let repeat_setup = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"other","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(repeat_setup.status(), StatusCode::CONFLICT);

    let wrong_login = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"username":"admin","password":"wrong"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(wrong_login.status(), StatusCode::UNAUTHORIZED);

    let login_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"admin","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login_response.status(), StatusCode::OK);

    let logout_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/logout")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(logout_response.status(), StatusCode::NO_CONTENT);

    let after_logout = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(after_logout.status(), StatusCode::UNAUTHORIZED);

    let api_key_response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/artist")
                .header("x-api-key", API_KEY)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(api_key_response.status(), StatusCode::OK);
}
