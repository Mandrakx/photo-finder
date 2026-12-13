CREATE TABLE local_source_identities (
    source_id TEXT PRIMARY KEY REFERENCES sources (source_id) ON DELETE CASCADE,
    root_identity BLOB NOT NULL UNIQUE CHECK (length(root_identity) > 0)
) STRICT;
