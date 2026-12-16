CREATE TABLE settings (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    schema_version INTEGER NOT NULL,
    minimum_reader_version INTEGER NOT NULL
) STRICT;
INSERT INTO settings VALUES (1, 1, 1);

CREATE TABLE serialized_indexes (
    index_id TEXT PRIMARY KEY CHECK (length(index_id) > 0),
    model_version TEXT NOT NULL CHECK (length(model_version) > 0),
    generation INTEGER NOT NULL CHECK (generation > 0),
    payload BLOB NOT NULL CHECK (length(payload) > 0)
) STRICT;

CREATE TABLE index_members (
    index_id TEXT NOT NULL REFERENCES serialized_indexes (index_id) ON DELETE CASCADE,
    vector_key INTEGER NOT NULL CHECK (vector_key >= 0),
    entity_id TEXT NOT NULL CHECK (length(entity_id) > 0),
    revision INTEGER NOT NULL CHECK (revision > 0),
    PRIMARY KEY (index_id, vector_key),
    UNIQUE (index_id, entity_id)
) STRICT;
