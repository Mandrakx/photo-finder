CREATE TABLE settings (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    schema_version INTEGER NOT NULL,
    minimum_reader_version INTEGER NOT NULL
) STRICT;
INSERT INTO settings VALUES (1, 1, 1);

CREATE TABLE perceptual_hashes (
    content_id TEXT NOT NULL CHECK (length(content_id) > 0),
    algorithm_version TEXT NOT NULL CHECK (length(algorithm_version) > 0),
    fingerprint BLOB NOT NULL CHECK (length(fingerprint) > 0),
    PRIMARY KEY (content_id, algorithm_version)
) STRICT;
