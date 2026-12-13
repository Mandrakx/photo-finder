CREATE TABLE sources (
    source_id TEXT PRIMARY KEY CHECK (length(source_id) > 0),
    root_path TEXT NOT NULL CHECK (length(root_path) > 0),
    kind TEXT NOT NULL CHECK (kind IN ('local', 'unc'))
) STRICT;

CREATE TABLE photos (
    photo_id TEXT PRIMARY KEY CHECK (length(photo_id) > 0),
    annotation_revision INTEGER NOT NULL DEFAULT 0 CHECK (annotation_revision >= 0)
) STRICT;

CREATE TABLE contents (
    content_id TEXT PRIMARY KEY CHECK (length(content_id) > 0),
    byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
    blake3 BLOB UNIQUE CHECK (blake3 IS NULL OR length(blake3) = 32)
) STRICT;

CREATE TABLE files (
    file_id TEXT PRIMARY KEY CHECK (length(file_id) > 0),
    photo_id TEXT NOT NULL REFERENCES photos (photo_id),
    source_id TEXT NOT NULL REFERENCES sources (source_id),
    content_id TEXT NOT NULL REFERENCES contents (content_id),
    relative_path TEXT NOT NULL CHECK (
        length(relative_path) > 0
        AND substr(relative_path, 1, 1) <> '/'
        AND substr(relative_path, -1) <> '/'
        AND instr(relative_path, '//') = 0
        AND instr(relative_path, char(92)) = 0
        AND instr(relative_path, ':') = 0
        AND instr(relative_path, char(0)) = 0
        AND instr('/' || relative_path || '/', '/./') = 0
        AND instr('/' || relative_path || '/', '/../') = 0
    ),
    location_key TEXT NOT NULL CHECK (length(location_key) > 0),
    file_revision INTEGER NOT NULL CHECK (file_revision >= 1),
    UNIQUE (source_id, relative_path),
    UNIQUE (source_id, location_key),
    UNIQUE (file_id, file_revision)
) STRICT;

CREATE TABLE file_metadata (
    file_id TEXT NOT NULL,
    file_revision INTEGER NOT NULL,
    captured_at TEXT,
    latitude REAL,
    longitude REAL,
    extracted_json TEXT NOT NULL DEFAULT '{}' CHECK (
        CASE WHEN json_valid(extracted_json) THEN json_type(extracted_json) = 'object' ELSE 0 END
    ),
    PRIMARY KEY (file_id, file_revision),
    FOREIGN KEY (file_id, file_revision) REFERENCES files (file_id, file_revision) ON DELETE CASCADE,
    CHECK (
        (latitude IS NULL AND longitude IS NULL)
        OR (latitude IS NOT NULL AND longitude IS NOT NULL
            AND latitude BETWEEN -90 AND 90 AND longitude BETWEEN -180 AND 180)
    )
) STRICT;

CREATE TABLE analyses (
    analysis_id TEXT PRIMARY KEY CHECK (length(analysis_id) > 0),
    content_id TEXT NOT NULL REFERENCES contents (content_id),
    kind TEXT NOT NULL CHECK (length(kind) > 0),
    model_id TEXT NOT NULL CHECK (length(model_id) > 0),
    model_version TEXT NOT NULL CHECK (length(model_version) > 0),
    payload_json TEXT NOT NULL CHECK (json_valid(payload_json)),
    UNIQUE (content_id, kind, model_id, model_version)
) STRICT;

CREATE TABLE corrections (
    correction_id TEXT PRIMARY KEY CHECK (length(correction_id) > 0),
    photo_id TEXT NOT NULL REFERENCES photos (photo_id) ON DELETE CASCADE,
    field TEXT NOT NULL CHECK (length(field) > 0),
    value_json TEXT NOT NULL CHECK (json_valid(value_json)),
    UNIQUE (photo_id, field)
) STRICT;

CREATE TABLE people (
    person_id TEXT PRIMARY KEY CHECK (length(person_id) > 0),
    display_name TEXT NOT NULL CHECK (length(trim(display_name)) > 0)
) STRICT;

CREATE TABLE photo_people (
    photo_id TEXT NOT NULL REFERENCES photos (photo_id) ON DELETE CASCADE,
    person_id TEXT NOT NULL REFERENCES people (person_id),
    PRIMARY KEY (photo_id, person_id)
) STRICT;

CREATE TABLE places (
    place_id TEXT PRIMARY KEY CHECK (length(place_id) > 0),
    label TEXT NOT NULL CHECK (length(trim(label)) > 0),
    country_code TEXT CHECK (country_code IS NULL OR country_code GLOB '[A-Z][A-Z]'),
    region TEXT,
    locality TEXT
) STRICT;

CREATE TABLE file_places (
    file_id TEXT NOT NULL,
    file_revision INTEGER NOT NULL,
    place_id TEXT NOT NULL REFERENCES places (place_id),
    PRIMARY KEY (file_id, file_revision),
    FOREIGN KEY (file_id, file_revision)
        REFERENCES file_metadata (file_id, file_revision) ON DELETE CASCADE
) STRICT;

CREATE TABLE photo_place_overrides (
    photo_id TEXT PRIMARY KEY REFERENCES photos (photo_id) ON DELETE CASCADE,
    place_id TEXT REFERENCES places (place_id)
) STRICT;
