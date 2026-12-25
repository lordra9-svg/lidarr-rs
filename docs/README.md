# lidarr-rs docs

- `../README.md`: setup, configuration, API overview, migrations, and architecture.
- API base path: `/api/v1`.
- Resource conventions follow Lidarr v1 JSON shapes (`camelCase`, `ArtistResource`, `AlbumResource`, validation arrays).
- Current scope: authentication, system status, artist and album CRUD with MusicBrainz id validation, and empty queue paging.
- Planned next: MusicBrainz metadata lookup/refresh, track/release modeling, root folders and profiles, indexers/download clients, import pipeline, command queue.
