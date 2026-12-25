CREATE TABLE IF NOT EXISTS artists (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    foreign_artist_id TEXT NOT NULL UNIQUE,
    artist_name TEXT NOT NULL,
    sort_name TEXT NOT NULL,
    artist_type TEXT NOT NULL DEFAULT 'Person',
    status TEXT NOT NULL DEFAULT 'continuing',
    ended INTEGER NOT NULL DEFAULT 0 CHECK (ended IN (0, 1)),
    overview TEXT,
    disambiguation TEXT,
    genres TEXT NOT NULL DEFAULT '[]',
    monitored INTEGER NOT NULL DEFAULT 1 CHECK (monitored IN (0, 1)),
    quality_profile_id INTEGER NOT NULL DEFAULT 1,
    metadata_profile_id INTEGER NOT NULL DEFAULT 1,
    root_folder_path TEXT,
    path TEXT,
    added TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS albums (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE CASCADE,
    foreign_album_id TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    sort_title TEXT NOT NULL,
    album_type TEXT NOT NULL DEFAULT 'Album',
    release_date TEXT,
    overview TEXT,
    genres TEXT NOT NULL DEFAULT '[]',
    monitored INTEGER NOT NULL DEFAULT 1 CHECK (monitored IN (0, 1)),
    added TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS albums_artist_id ON albums(artist_id);
