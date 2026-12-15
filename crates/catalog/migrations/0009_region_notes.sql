CREATE TABLE photo_region_notes (
    file_id TEXT NOT NULL REFERENCES files (file_id) ON DELETE CASCADE,
    content_id TEXT NOT NULL REFERENCES contents (content_id),
    ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
    x REAL NOT NULL CHECK (x >= 0),
    y REAL NOT NULL CHECK (y >= 0),
    width REAL NOT NULL CHECK (width > 0),
    height REAL NOT NULL CHECK (height > 0),
    note TEXT NOT NULL CHECK (length(trim(note)) > 0 AND instr(note, char(0)) = 0),
    PRIMARY KEY (file_id, content_id, ordinal),
    CHECK (x + width <= 1 AND y + height <= 1)
) STRICT, WITHOUT ROWID;
