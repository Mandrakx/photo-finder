CREATE TABLE hidden_face_regions (
    face_id TEXT PRIMARY KEY REFERENCES face_regions(face_id) ON DELETE CASCADE
) STRICT;

CREATE VIEW visible_face_regions AS
SELECT r.* FROM current_face_regions r
WHERE NOT EXISTS (SELECT 1 FROM hidden_face_regions h WHERE h.face_id = r.face_id);
