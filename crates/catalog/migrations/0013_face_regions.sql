-- La zone appartient à une photo et à une révision du fichier. Garder la
-- provenance même si une analyse en cache est remplacée ultérieurement.
CREATE TABLE face_regions (
    face_id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    photo_id TEXT NOT NULL REFERENCES photos (photo_id) ON DELETE CASCADE,
    file_id TEXT NOT NULL,
    file_revision INTEGER NOT NULL CHECK (file_revision >= 1),
    content_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    model_version TEXT NOT NULL,
    detection_index INTEGER NOT NULL CHECK (detection_index >= 0),
    x REAL NOT NULL CHECK (x BETWEEN 0 AND 1),
    y REAL NOT NULL CHECK (y BETWEEN 0 AND 1),
    width REAL NOT NULL CHECK (width > 0 AND width <= 1 AND x + width <= 1.000000001),
    height REAL NOT NULL CHECK (height > 0 AND height <= 1 AND y + height <= 1.000000001),
    score REAL NOT NULL CHECK (score BETWEEN 0 AND 1),
    UNIQUE (photo_id, file_id, file_revision, content_id, model_id, model_version, detection_index)
) STRICT;

INSERT INTO face_regions (photo_id, file_id, file_revision, content_id, model_id,
                          model_version, detection_index, x, y, width, height, score)
SELECT f.photo_id, f.file_id, f.file_revision, f.content_id, a.model_id, a.model_version,
       box.key, box.value ->> '$.x', box.value ->> '$.y', box.value ->> '$.width',
       box.value ->> '$.height', box.value ->> '$.score'
FROM analyses AS a
JOIN files AS f USING (content_id)
JOIN json_each(a.payload_json, '$.faces') AS box
WHERE a.kind = 'faces' AND a.model_id = 'yunet' AND a.model_version = '2023mar';
