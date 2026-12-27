# lidarr-rs

A music automation server written in Rust, inspired by Lidarr. The project is
MIT licensed and starts with a small, testable core: artists, albums, a SQLite
database, and a versioned HTTP API.

The public API targets **Lidarr v1 compatibility** under `/api/v1`.
Implemented so far:

- `GET /api/v1/system/status` (Lidarr `SystemResource` shape)
- `GET /api/v1/artist` (optional `foreignArtistId` filter) and `POST /api/v1/artist`
- `GET /api/v1/artist/{id}`, `PUT /api/v1/artist/{id}`, `DELETE /api/v1/artist/{id}`
- `GET /api/v1/album` (optional `artistId` filter) and `POST /api/v1/album`
- `GET /api/v1/album/{id}`, `PUT /api/v1/album/{id}`, `DELETE /api/v1/album/{id}`
- `GET /api/v1/queue` (empty Lidarr paging envelope)
- `GET /api/v1/indexer`, `POST /api/v1/indexer`, `GET /api/v1/indexer/{id}`,
  `PUT /api/v1/indexer/{id}`, `DELETE /api/v1/indexer/{id}`,
  `GET /api/v1/indexer/schema`, and `POST /api/v1/indexer/test` for
  Prowlarr-style Newznab/Torznab provider sync (secret-like fields, including
  `_`/`-` name variants, are masked on output when non-empty)
- Lidarr v1 style `ArtistResource`, `AlbumResource`, and `IndexerResource`
  responses with validation failure arrays

First-run setup and session auth are lidarr-rs extensions under
`/api/v1/auth`: `status`, `setup`, `login`, `logout`, and `me`. All other
`/api/v1` routes require either a session cookie or an `X-Api-Key` header.
On a fresh database, call `POST /api/v1/auth/setup` once to create the first
user. The API key is generated on first use and logged.

## Status

Implemented:

- Axum HTTP server with tracing and authentication middleware
- SQLite storage with migrations
- MusicBrainz-id validation, artist sorting, album type/date validation and
  normalized duplicate checking
- Lidarr v1-compatible artist and album CRUD with 201/202 status codes and `Location` headers
- System status resource compatible with Lidarr v1
- Empty queue paging envelope
- Provider-style indexer CRUD, schema templates, secret masking (secret-like
  names, including `_`/`-` variants, with any non-empty value), and test endpoint
- Session-cookie and API-key authentication with first-run setup
- Integration tests covering the API

Planned:

- MusicBrainz metadata lookup and refresh
- More Lidarr v1 resources: `rootfolder`, `qualityprofile`, `metadataprofile`, `tag`, `history`, `command`
- Track and release modeling
- Download clients
- Import pipeline, file organization, naming configuration, and scheduler/task queue

## Run

```bash
cargo run
```

Defaults:

- Listen: `0.0.0.0:8686`
- Database: `sqlite://data/lidarr-rs.db?mode=rwc`

Environment:

| Variable | Default |
|---|---|
| `LIDARR_RS_HOST` | `0.0.0.0` |
| `LIDARR_RS_PORT` | `8686` |
| `LIDARR_RS_DATABASE_URL` | `sqlite://data/lidarr-rs.db?mode=rwc` |
| `LIDARR_RS_API_KEY` | generated on first use and stored in the database |
| `LIDARR_RS_SECURE_COOKIES` | `false` (set `true` behind HTTPS) |

## API

```text
GET    /health

POST   /api/v1/auth/setup
POST   /api/v1/auth/login
POST   /api/v1/auth/logout
GET    /api/v1/auth/status
GET    /api/v1/auth/me

GET    /api/v1/system/status

GET    /api/v1/artist
POST   /api/v1/artist
GET    /api/v1/artist/{id}
PUT    /api/v1/artist/{id}
DELETE /api/v1/artist/{id}

GET    /api/v1/album
POST   /api/v1/album
GET    /api/v1/album/{id}
PUT    /api/v1/album/{id}
DELETE /api/v1/album/{id}

GET    /api/v1/queue

GET    /api/v1/indexer
POST   /api/v1/indexer
GET    /api/v1/indexer/schema
POST   /api/v1/indexer/test
GET    /api/v1/indexer/{id}
PUT    /api/v1/indexer/{id}
DELETE /api/v1/indexer/{id}
```

Example:

```bash
curl -X POST http://localhost:8686/api/v1/auth/setup \
  -H 'content-type: application/json' \
  -d '{"username":"admin","password":"a-long-password"}'

curl -X POST http://localhost:8686/api/v1/artist \
  -H 'x-api-key: <key>' \
  -H 'content-type: application/json' \
  -d '{"foreignArtistId":"b10bbbfc-cf9e-42e0-be17-e2c3e1d2600d","artistName":"The Beatles","artistType":"Group"}'
```

## Database migrations and rollback

SQLx records applied migrations in `_sqlx_migrations`. Once a migration is
applied, an older binary that only embeds earlier migrations rejects the
database at startup under default SQLx validation. Before upgrading, stop the
server and take a verified backup of the SQLite database. To restore an earlier
binary, stop the server, restore the verified pre-upgrade backup, and start the
earlier binary. Because a snapshot can also restore sessions logged out after
the backup, invalidate sessions before starting the earlier binary if needed,
for example with `DELETE FROM sessions;`.

## Static musl build

```bash
rustup target add x86_64-unknown-linux-musl
MUSL_CC=/path/to/x86_64-linux-musl-gcc ./scripts/build-musl.sh
```

The result is a static-pie binary at
`target/x86_64-unknown-linux-musl/release/lidarr-rs`. On distributions with
`musl-tools`, `MUSL_CC=musl-gcc`.

## Test

```bash
cargo test
```

## Architecture

```text
HTTP (Axum)  ->  services  ->  repository traits  ->  SQLite implementation
```

- **API** handlers only translate HTTP to service calls and DTOs. They contain no SQL.
- **Services** hold domain rules: validation, sort names, album ownership, timestamps.
- **Repositories** are traits. `repositories/sqlite` is the SQLite implementation.
- **AppState** holds service objects, not a database pool.
- `bootstrap::sqlite_state` is the composition root that wires SQLite repositories into services.

## Layout

```text
src/
  api/             HTTP handlers, Lidarr v1 resources, request DTOs
  bootstrap.rs     composition root (SQLite state)
  config.rs        environment configuration
  db.rs            SQLite pool and migrations
  error.rs         API error and validation failure mapping
  models.rs        domain records and API-adjacent models
  repositories/    repository traits and SQLite implementation
  services/        auth, artist, and album domain rules
  state.rs         shared application state
  lib.rs           router construction
  main.rs          process startup and graceful shutdown
migrations/        SQLx migrations
tests/             HTTP integration tests
```
