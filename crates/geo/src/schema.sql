CREATE TABLE attribution (
    singleton INTEGER PRIMARY KEY CHECK (singleton=1),
    release TEXT NOT NULL,
    provider TEXT NOT NULL,
    source TEXT NOT NULL,
    license TEXT NOT NULL,
    license_url TEXT NOT NULL
) STRICT;

CREATE TABLE localities (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    latitude REAL NOT NULL,
    longitude REAL NOT NULL,
    feature_code TEXT NOT NULL,
    country_code TEXT,
    admin1_code TEXT
) STRICT;
