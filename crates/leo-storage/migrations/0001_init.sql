CREATE TABLE apps (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT    NOT NULL,
    exe_path    TEXT    NOT NULL,
    args        TEXT    NOT NULL DEFAULT '',
    work_dir    TEXT,
    icon_path   TEXT,
    category    TEXT    NOT NULL DEFAULT 'game',
    created_at  INTEGER NOT NULL
);

CREATE TABLE profiles (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT    NOT NULL UNIQUE,
    color       TEXT    NOT NULL DEFAULT '#7C5CFF',
    notes       TEXT,
    created_at  INTEGER NOT NULL
);

CREATE TABLE instances (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    app_id              INTEGER NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
    profile_id          INTEGER REFERENCES profiles(id) ON DELETE SET NULL,
    box_name            TEXT    NOT NULL UNIQUE,
    display_name        TEXT    NOT NULL,
    preset              TEXT    NOT NULL DEFAULT 'game',
    window_layout_json  TEXT,
    auto_restart        INTEGER NOT NULL DEFAULT 0,
    created_at          INTEGER NOT NULL
);
CREATE INDEX idx_instances_app ON instances(app_id);

CREATE TABLE instance_runs (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    instance_id  INTEGER NOT NULL REFERENCES instances(id) ON DELETE CASCADE,
    started_at   INTEGER NOT NULL,
    stopped_at   INTEGER,
    exit_code    INTEGER
);

CREATE TABLE settings (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL
);
