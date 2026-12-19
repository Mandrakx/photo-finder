CREATE TABLE face_embeddings (
    face_id TEXT NOT NULL REFERENCES face_regions (face_id) ON DELETE CASCADE,
    generation TEXT NOT NULL,
    vector BLOB NOT NULL CHECK (length(vector) = 512),
    PRIMARY KEY (face_id, generation)
) STRICT;

CREATE VIEW current_face_regions AS
SELECT r.*
FROM gallery_primary_file p
JOIN files f USING (file_id)
JOIN face_regions r ON r.file_id = f.file_id AND r.photo_id = p.photo_id
    AND r.file_revision = f.file_revision AND r.content_id = f.content_id;
