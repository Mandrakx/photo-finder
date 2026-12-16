CREATE TABLE albums (
    album_id TEXT PRIMARY KEY CHECK (length(album_id) > 0 AND instr(album_id, char(0)) = 0),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0 AND instr(name, char(0)) = 0)
) STRICT;

CREATE TABLE album_photos (
    album_id TEXT NOT NULL REFERENCES albums (album_id) ON DELETE CASCADE,
    photo_id TEXT NOT NULL REFERENCES photos (photo_id) ON DELETE CASCADE,
    PRIMARY KEY (album_id, photo_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX album_photos_by_photo ON album_photos (photo_id);
