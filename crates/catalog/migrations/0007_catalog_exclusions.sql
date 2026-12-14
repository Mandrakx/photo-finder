CREATE TABLE catalog_exclusions (
    photo_id TEXT PRIMARY KEY NOT NULL REFERENCES photos(photo_id) ON DELETE CASCADE
) STRICT;

CREATE VIEW visible_photos AS
SELECT p.photo_id, p.annotation_revision
FROM photos AS p
WHERE NOT EXISTS (
    SELECT 1 FROM catalog_exclusions AS e WHERE e.photo_id = p.photo_id
);
