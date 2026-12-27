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
    assert_eq!(body["migrationVersion"], 3);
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

fn prowlarr_indexer_body(name: &str, implementation: &str, api_key: &str) -> String {
    serde_json::json!({
        "id": 0,
        "name": name,
        "fields": [
            {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/1/"},
            {"order": 1, "name": "apiPath", "value": "/api"},
            {"order": 2, "name": "apiKey", "value": api_key},
            {"order": 3, "name": "categories", "value": [2000, 5000]}
        ],
        "implementationName": implementation,
        "implementation": implementation,
        "configContract": format!("{implementation}Settings"),
        "infoLink": "",
        "tags": [],
        "presets": [],
        "enableRss": true,
        "enableAutomaticSearch": true,
        "enableInteractiveSearch": true,
        "supportsRss": true,
        "supportsSearch": true,
        "protocol": "usenet",
        "priority": 25,
        "downloadClientId": 0,
        "added": "2026-12-27T04:00:00Z"
    })
    .to_string()
}

async fn post_json(app: &axum::Router, uri: &str, body: String) -> axum::response::Response {
    app.clone()
        .oneshot(
            authed(Request::post(uri))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn put_json(app: &axum::Router, uri: &str, body: String) -> axum::response::Response {
    app.clone()
        .oneshot(
            authed(Request::put(uri))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn get_request(app: &axum::Router, uri: &str) -> axum::response::Response {
    app.clone()
        .oneshot(
            authed(Request::builder())
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn delete_request(app: &axum::Router, uri: &str) -> axum::response::Response {
    app.clone()
        .oneshot(authed(Request::delete(uri)).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn indexer_crud_lifecycle_uses_provider_api() {
    let app = test_app().await;
    let create = post_json(
        &app,
        "/api/v1/indexer?forceSave=true",
        prowlarr_indexer_body("NZB A (Prowlarr)", "Newznab", "secret-value"),
    )
    .await;
    assert_eq!(create.status(), StatusCode::CREATED);
    let location = create
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    let body = response_json(create).await;
    let id = body["id"].as_i64().unwrap();
    assert_eq!(location, format!("/api/v1/indexer/{id}"));
    assert_eq!(body["name"], "NZB A (Prowlarr)");
    assert_eq!(body["implementationName"], "Newznab");
    assert_eq!(body["implementation"], "Newznab");
    assert_eq!(body["configContract"], "NewznabSettings");
    assert_eq!(body["protocol"], "usenet");
    assert_eq!(body["infoLink"], "");
    assert_eq!(body["tags"], serde_json::json!([]));
    assert_eq!(body["presets"], serde_json::json!([]));
    assert_eq!(body["enableRss"], true);
    assert_eq!(body["enableAutomaticSearch"], true);
    assert_eq!(body["enableInteractiveSearch"], true);
    assert_eq!(body["supportsRss"], true);
    assert_eq!(body["supportsSearch"], true);
    assert_eq!(body["priority"], 25);
    assert_eq!(body["downloadClientId"], 0);
    assert!(body["added"].is_string());
    let fields = body["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0]["name"], "baseUrl");
    assert_eq!(fields[0]["value"], "http://prowlarr:9696/1/");
    assert_eq!(fields[2]["name"], "apiKey");
    assert_eq!(fields[2]["value"], "********");
    assert_eq!(fields[3]["value"], serde_json::json!([2000, 5000]));

    let fetched = get_request(&app, &format!("/api/v1/indexer/{id}")).await;
    assert_eq!(fetched.status(), StatusCode::OK);
    let fetched = response_json(fetched).await;
    assert_eq!(fetched["id"], id);
    assert_eq!(fetched["fields"][2]["value"], "********");

    let listed = get_request(&app, "/api/v1/indexer").await;
    assert_eq!(listed.status(), StatusCode::OK);
    let listed = response_json(listed).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);

    let update_body = serde_json::json!({
        "id": 999,
        "name": "NZB B (Prowlarr)",
        "priority": 40,
        "fields": [
            {"order": 0, "name": "apiKey", "value": "********"},
            {"order": 1, "name": "categories", "value": [3000]}
        ]
    })
    .to_string();
    let update = put_json(
        &app,
        &format!("/api/v1/indexer/{id}?forceSave=true"),
        update_body,
    )
    .await;
    assert_eq!(update.status(), StatusCode::ACCEPTED);
    let update_location = update
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(update_location, format!("/api/v1/indexer/{id}"));
    let updated = response_json(update).await;
    assert_eq!(updated["id"], id);
    assert_eq!(updated["name"], "NZB B (Prowlarr)");
    assert_eq!(updated["priority"], 40);
    let fields = updated["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 2);
    assert_eq!(fields[0]["name"], "apiKey");
    assert_eq!(fields[0]["value"], "********");
    assert_eq!(fields[1]["name"], "categories");
    assert_eq!(fields[1]["value"], serde_json::json!([3000]));

    // A second masked update proves the original secret value was preserved.
    let update_again = put_json(
        &app,
        &format!("/api/v1/indexer/{id}"),
        serde_json::json!({
            "fields": [{"name": "apiKey", "value": "********"}]
        })
        .to_string(),
    )
    .await;
    assert_eq!(update_again.status(), StatusCode::ACCEPTED);

    let deleted = delete_request(&app, &format!("/api/v1/indexer/{id}")).await;
    assert_eq!(deleted.status(), StatusCode::OK);
    assert_eq!(response_json(deleted).await, serde_json::json!({}));

    let missing = get_request(&app, &format!("/api/v1/indexer/{id}")).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    let missing = response_json(missing).await;
    assert!(missing["message"].is_string());

    let missing_delete = delete_request(&app, &format!("/api/v1/indexer/{id}")).await;
    assert_eq!(missing_delete.status(), StatusCode::NOT_FOUND);

    let missing_update = put_json(
        &app,
        &format!("/api/v1/indexer/{id}"),
        r#"{"name":"Nope"}"#.to_string(),
    )
    .await;
    assert_eq!(missing_update.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn indexer_masking_and_placeholder_rules() {
    let app = test_app().await;

    let rejected = post_json(
        &app,
        "/api/v1/indexer",
        prowlarr_indexer_body("Placeholder", "Newznab", "********"),
    )
    .await;
    assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(rejected).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"]
            .as_str()
            .unwrap()
            .starts_with("fields")
            && error["errorMessage"]
                .as_str()
                .unwrap()
                .contains("requires a value")
    }));
    assert_eq!(
        response_json(get_request(&app, "/api/v1/indexer").await)
            .await
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let create_body = serde_json::json!({
        "name": "Secrets",
        "implementation": "Newznab",
        "fields": [
            {"order": 0, "name": "baseUrl", "value": "http://example.invalid/"},
            {"order": 1, "name": "apiKey", "value": "real-secret"},
            {"order": 2, "name": "password", "value": "hunter2"},
            {"order": 3, "name": "emptyToken", "value": ""}
        ]
    })
    .to_string();
    let create = post_json(&app, "/api/v1/indexer", create_body).await;
    assert_eq!(create.status(), StatusCode::CREATED);
    let created = response_json(create).await;
    let id = created["id"].as_i64().unwrap();
    let raw = created.to_string();
    assert!(!raw.contains("real-secret"));
    assert!(!raw.contains("hunter2"));
    let fields = created["fields"].as_array().unwrap();
    assert_eq!(fields[0]["value"], "http://example.invalid/");
    assert_eq!(fields[1]["value"], "********");
    assert_eq!(fields[2]["value"], "********");
    assert_eq!(fields[3]["value"], "");

    // Omitted fields preserve existing stored values.
    let update = put_json(
        &app,
        &format!("/api/v1/indexer/{id}"),
        r#"{"priority":30}"#.to_string(),
    )
    .await;
    assert_eq!(update.status(), StatusCode::ACCEPTED);
    let updated = response_json(update).await;
    assert_eq!(updated["priority"], 30);
    assert_eq!(updated["fields"].as_array().unwrap().len(), 4);
    assert_eq!(updated["fields"][1]["value"], "********");

    // Masked password resolves against the stored value.
    let update = put_json(
        &app,
        &format!("/api/v1/indexer/{id}"),
        serde_json::json!({
            "fields": [
                {"name": "password", "value": "********"},
                {"name": "apiKey", "value": "********"},
                {"name": "emptyToken", "value": "********"}
            ]
        })
        .to_string(),
    )
    .await;
    assert_eq!(update.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(update).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["errorMessage"]
            .as_str()
            .unwrap()
            .contains("emptyToken")
    }));
}

#[tokio::test]
async fn indexer_rejects_generated_config_contract_over_limit() {
    let app = test_app().await;
    let implementation = "a".repeat(100);
    let body = serde_json::json!({
        "name": "Long Implementation",
        "implementation": implementation,
        "fields": [{"name": "baseUrl", "value": "http://example.invalid"}]
    })
    .to_string();
    let create = post_json(&app, "/api/v1/indexer", body.clone()).await;
    assert_eq!(create.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(create).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "configContract"
            && error["errorMessage"] == "ConfigContract must not exceed 100 characters"
    }));

    let probe = post_json(&app, "/api/v1/indexer/test", body.clone()).await;
    assert_eq!(probe.status(), StatusCode::BAD_REQUEST);

    let explicit = serde_json::json!({
        "name": "Long Implementation",
        "implementation": implementation,
        "configContract": "CustomSettings",
        "fields": [{"name": "baseUrl", "value": "http://example.invalid"}]
    })
    .to_string();
    let created = post_json(&app, "/api/v1/indexer", explicit).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created = response_json(created).await;
    assert_eq!(created["configContract"], "CustomSettings");
}

#[tokio::test]
async fn indexer_validation_errors_use_failure_arrays() {
    let app = test_app().await;

    let create = post_json(
        &app,
        "/api/v1/indexer",
        r#"{"name":"My Indexer","implementation":"Newznab"}"#.to_string(),
    )
    .await;
    assert_eq!(create.status(), StatusCode::CREATED);
    let id = response_json(create).await["id"].as_i64().unwrap();

    let duplicate = post_json(
        &app,
        "/api/v1/indexer",
        r#"{"name":"my indexer","implementation":"Newznab"}"#.to_string(),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(duplicate).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "name"
            && error["errorMessage"].is_string()
            && error["severity"] == "error"
    }));

    let invalid = post_json(
        &app,
        "/api/v1/indexer",
        serde_json::json!({
            "name": "  ",
            "implementation": "  ",
            "configContract": "  ",
            "priority": 0,
            "tags": [1, -1],
            "fields": [
                {"name": "apiKey", "value": "x"},
                {"name": "APIKEY", "value": "y"},
                {"name": "", "value": "z"},
                {"name": "badOrder", "order": "first", "value": 1},
                "not-an-object"
            ]
        })
        .to_string(),
    )
    .await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(invalid).await;
    let errors = errors.as_array().unwrap();
    for property in [
        "name",
        "implementation",
        "configContract",
        "priority",
        "tags",
    ] {
        assert!(
            errors
                .iter()
                .any(|error| error["propertyName"] == property && error["severity"] == "error"),
            "missing validation error for {property}"
        );
    }
    for index in [1, 2, 3, 4] {
        let prefix = format!("fields[{index}]");
        assert!(
            errors.iter().any(|error| error["propertyName"]
                .as_str()
                .is_some_and(|property| property.starts_with(&prefix))),
            "missing validation error for {prefix}"
        );
    }

    let bad_priority = post_json(
        &app,
        "/api/v1/indexer",
        r#"{"name":"Other","implementation":"Newznab","priority":51}"#.to_string(),
    )
    .await;
    assert_eq!(bad_priority.status(), StatusCode::BAD_REQUEST);

    let update_duplicate = put_json(
        &app,
        &format!("/api/v1/indexer/{id}"),
        r#"{"name":"MY INDEXER"}"#.to_string(),
    )
    .await;
    assert_eq!(update_duplicate.status(), StatusCode::ACCEPTED);

    let update_bad = put_json(
        &app,
        &format!("/api/v1/indexer/{id}"),
        r#"{"priority":100,"tags":[-5]}"#.to_string(),
    )
    .await;
    assert_eq!(update_bad.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn indexer_schema_templates_and_protocols() {
    let app = test_app().await;

    let schema = get_request(&app, "/api/v1/indexer/schema").await;
    assert_eq!(schema.status(), StatusCode::OK);
    let schema = response_json(schema).await;
    let templates = schema.as_array().unwrap();
    assert_eq!(templates.len(), 2);
    assert_eq!(templates[0]["id"], 0);
    assert_eq!(templates[0]["name"], "Newznab");
    assert_eq!(templates[0]["implementation"], "Newznab");
    assert_eq!(templates[0]["implementationName"], "Newznab");
    assert_eq!(templates[0]["configContract"], "NewznabSettings");
    assert_eq!(templates[0]["protocol"], "usenet");
    assert_eq!(templates[0]["priority"], 25);
    assert_eq!(templates[0]["downloadClientId"], 0);
    let fields = templates[0]["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0]["order"], 0);
    assert_eq!(fields[0]["name"], "baseUrl");
    assert_eq!(fields[0]["value"], "");
    assert_eq!(fields[1]["name"], "apiPath");
    assert_eq!(fields[1]["value"], "/api");
    assert_eq!(fields[2]["name"], "apiKey");
    assert_eq!(fields[2]["value"], "");
    assert_eq!(fields[3]["name"], "categories");
    assert_eq!(fields[3]["value"], serde_json::json!([]));
    assert_eq!(templates[1]["name"], "Torznab");
    assert_eq!(templates[1]["implementation"], "Torznab");
    assert_eq!(templates[1]["configContract"], "TorznabSettings");
    assert_eq!(templates[1]["protocol"], "torrent");

    let torznab = post_json(
        &app,
        "/api/v1/indexer",
        r#"{"name":"Tor","implementation":"torznab"}"#.to_string(),
    )
    .await;
    assert_eq!(torznab.status(), StatusCode::CREATED);
    let torznab = response_json(torznab).await;
    assert_eq!(torznab["implementation"], "Torznab");
    assert_eq!(torznab["implementationName"], "Torznab");
    assert_eq!(torznab["configContract"], "TorznabSettings");
    assert_eq!(torznab["protocol"], "torrent");

    let custom_torznab = post_json(
        &app,
        "/api/v1/indexer",
        r#"{"name":"Custom Tor","implementation":"Custom","configContract":"CustomTorznabSettings"}"#
            .to_string(),
    )
    .await;
    assert_eq!(custom_torznab.status(), StatusCode::CREATED);
    let custom_torznab = response_json(custom_torznab).await;
    assert_eq!(custom_torznab["implementation"], "Custom");
    assert_eq!(custom_torznab["protocol"], "torrent");

    let custom_usenet = post_json(
        &app,
        "/api/v1/indexer",
        r#"{"name":"Custom Usenet","implementation":"Custom"}"#.to_string(),
    )
    .await;
    assert_eq!(custom_usenet.status(), StatusCode::CREATED);
    let custom_usenet = response_json(custom_usenet).await;
    assert_eq!(custom_usenet["configContract"], "CustomSettings");
    assert_eq!(custom_usenet["protocol"], "usenet");

    // Case-insensitive ordering by name then id.
    let list = get_request(&app, "/api/v1/indexer").await;
    let list = response_json(list).await;
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|indexer| indexer["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Custom Tor", "Custom Usenet", "Tor"]);
}

#[tokio::test]
async fn indexer_test_endpoint_validates_without_persisting() {
    let app = test_app().await;

    let test_response = post_json(
        &app,
        "/api/v1/indexer/test",
        prowlarr_indexer_body("Test Only", "Newznab", "test-secret"),
    )
    .await;
    assert_eq!(test_response.status(), StatusCode::OK);
    let tested = response_json(test_response).await;
    assert_eq!(tested["id"], 0);
    assert_eq!(tested["name"], "Test Only");
    assert_eq!(tested["fields"][2]["value"], "********");
    assert!(!tested.to_string().contains("test-secret"));

    let list = response_json(get_request(&app, "/api/v1/indexer").await).await;
    assert_eq!(list.as_array().unwrap().len(), 0);

    let invalid = post_json(
        &app,
        "/api/v1/indexer/test",
        r#"{"name":"","implementation":""}"#.to_string(),
    )
    .await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    assert!(response_json(invalid).await.is_array());

    let create = post_json(
        &app,
        "/api/v1/indexer",
        prowlarr_indexer_body("Existing", "Newznab", "existing-secret"),
    )
    .await;
    let created = response_json(create).await;
    let id = created["id"].as_i64().unwrap();
    let added = created["added"].as_str().unwrap().to_string();

    let test_existing = post_json(
        &app,
        "/api/v1/indexer/test",
        serde_json::json!({
            "id": id,
            "name": "Renamed In Test",
            "fields": [
                {"name": "apiKey", "value": "********"},
                {"name": "categories", "value": [4000]}
            ]
        })
        .to_string(),
    )
    .await;
    assert_eq!(test_existing.status(), StatusCode::OK);
    let tested = response_json(test_existing).await;
    assert_eq!(tested["id"], id);
    assert_eq!(tested["name"], "Renamed In Test");
    assert_eq!(tested["added"], added);
    assert_eq!(tested["fields"][0]["value"], "********");

    let still_existing =
        response_json(get_request(&app, &format!("/api/v1/indexer/{id}")).await).await;
    assert_eq!(still_existing["name"], "Existing");
    assert_eq!(
        still_existing["fields"][3]["value"],
        serde_json::json!([2000, 5000])
    );

    let test_missing_masked = post_json(
        &app,
        "/api/v1/indexer/test",
        serde_json::json!({
            "id": 999,
            "name": "Missing",
            "implementation": "Newznab",
            "fields": [{"name": "apiKey", "value": "********"}]
        })
        .to_string(),
    )
    .await;
    assert_eq!(test_missing_masked.status(), StatusCode::BAD_REQUEST);

    let test_missing = post_json(
        &app,
        "/api/v1/indexer/test",
        serde_json::json!({
            "id": 999,
            "name": "Missing",
            "implementation": "Newznab",
            "fields": [{"name": "apiKey", "value": "real"}]
        })
        .to_string(),
    )
    .await;
    assert_eq!(test_missing.status(), StatusCode::OK);
    let tested = response_json(test_missing).await;
    assert_eq!(tested["id"], 999);
    assert_eq!(tested["fields"][0]["value"], "********");

    let list = response_json(get_request(&app, "/api/v1/indexer").await).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
}
