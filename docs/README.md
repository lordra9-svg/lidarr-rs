# lidarr-rs docs

- `../README.md`: setup, configuration, API overview, migrations, and architecture.
- API base path: `/api/v1`.
- Resource conventions follow Lidarr v1 JSON shapes (`camelCase`, `ArtistResource`, `AlbumResource`, `IndexerResource`, validation arrays).
- Current scope: authentication, system status, artist and album CRUD with MusicBrainz id validation, empty queue paging, and provider-style indexer CRUD (`/api/v1/indexer`, `/schema`, `/test`) with Newznab/Torznab templates and secret masking.
- Planned next: MusicBrainz metadata lookup/refresh, track/release modeling, root folders and profiles, download clients, import pipeline, command queue.
