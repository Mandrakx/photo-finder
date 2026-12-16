DROP TRIGGER photo_annotation_text_fts_insert;
DROP TRIGGER photo_annotation_text_fts_delete;
DROP TRIGGER photo_annotation_text_fts_update;
DROP TABLE photo_annotation_fts;

ALTER TABLE photo_annotation_text ADD COLUMN context_text TEXT NOT NULL DEFAULT '';

CREATE VIEW photo_context_text_source AS
SELECT p.photo_id, coalesce((
    SELECT group_concat(part, ' ')
    FROM (
        WITH RECURSIVE file_names(name) AS (
            SELECT relative_path FROM files WHERE photo_id = p.photo_id
            UNION ALL
            SELECT substr(name, instr(name, '/') + 1) FROM file_names WHERE instr(name, '/') > 0
        )
        SELECT name AS part FROM file_names WHERE instr(name, '/') = 0
        UNION ALL
        SELECT v.value
        FROM files AS f
        JOIN file_metadata AS m USING (file_id, file_revision)
        JOIN json_each(m.extracted_json) AS field
        JOIN json_each(CASE field.type
            WHEN 'array' THEN field.value
            WHEN 'text' THEN json_array(field.value)
            ELSE '[]'
        END) AS v
        WHERE f.photo_id = p.photo_id AND field.key IN ('title', 'description', 'keywords')
          AND v.type = 'text'
          AND (field.key = 'keywords' OR NOT EXISTS (
              SELECT 1 FROM corrections AS c WHERE c.photo_id = p.photo_id AND c.field = field.key
          ))
        UNION ALL
        SELECT a.name FROM album_photos AS ap JOIN albums AS a USING (album_id)
        WHERE ap.photo_id = p.photo_id
        UNION ALL
        SELECT person.display_name
        FROM photo_people AS pp JOIN people AS person USING (person_id)
        WHERE pp.photo_id = p.photo_id
        UNION ALL
        SELECT place.label || ' ' || coalesce(place.region, '') || ' ' || coalesce(place.locality, '')
        FROM places AS place
        WHERE place.place_id IN (
            SELECT place_id FROM photo_place_overrides WHERE photo_id = p.photo_id
            UNION ALL
            SELECT fp.place_id FROM files AS f JOIN file_places AS fp USING (file_id, file_revision)
            WHERE f.photo_id = p.photo_id AND NOT EXISTS (
                SELECT 1 FROM photo_place_overrides WHERE photo_id = p.photo_id
            )
        )
    )
), '') AS context_text
FROM photos AS p;

INSERT INTO photo_annotation_text (photo_id, text_value, context_text)
SELECT c.photo_id, a.text_value, c.context_text
FROM photo_context_text_source AS c JOIN photo_annotation_text_source AS a USING (photo_id)
WHERE true
ON CONFLICT (photo_id) DO UPDATE SET context_text = excluded.context_text;

CREATE VIRTUAL TABLE photo_annotation_fts USING fts5(
    text_value, context_text,
    content = 'photo_annotation_text',
    content_rowid = 'document_id',
    tokenize = 'unicode61 remove_diacritics 2'
);
INSERT INTO photo_annotation_fts (photo_annotation_fts) VALUES ('rebuild');

CREATE TRIGGER photo_annotation_text_fts_insert AFTER INSERT ON photo_annotation_text BEGIN
    INSERT INTO photo_annotation_fts (rowid, text_value, context_text)
    VALUES (new.document_id, new.text_value, new.context_text);
END;

CREATE TRIGGER photo_annotation_text_fts_delete AFTER DELETE ON photo_annotation_text BEGIN
    INSERT INTO photo_annotation_fts (photo_annotation_fts, rowid, text_value, context_text)
    VALUES ('delete', old.document_id, old.text_value, old.context_text);
END;

CREATE TRIGGER photo_annotation_text_fts_update AFTER UPDATE OF text_value, context_text ON photo_annotation_text
WHEN new.text_value <> old.text_value OR new.context_text <> old.context_text BEGIN
    INSERT INTO photo_annotation_fts (photo_annotation_fts, rowid, text_value, context_text)
    VALUES ('delete', old.document_id, old.text_value, old.context_text);
    INSERT INTO photo_annotation_fts (rowid, text_value, context_text)
    VALUES (new.document_id, new.text_value, new.context_text);
END;

CREATE TABLE photo_context_dirty (
    photo_id TEXT NOT NULL
) STRICT;

CREATE TRIGGER files_context_insert AFTER INSERT ON files BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER files_context_update AFTER UPDATE OF photo_id, relative_path ON files BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER files_context_delete AFTER DELETE ON files BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;

CREATE TRIGGER file_metadata_context_insert AFTER INSERT ON file_metadata BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM files WHERE file_id = new.file_id;
END;

CREATE TRIGGER file_metadata_context_update AFTER UPDATE OF file_id, file_revision, extracted_json ON file_metadata BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM files WHERE file_id = old.file_id
    UNION ALL SELECT photo_id FROM files WHERE file_id = new.file_id;
END;

CREATE TRIGGER file_metadata_context_delete AFTER DELETE ON file_metadata BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM files WHERE file_id = old.file_id;
END;

CREATE TRIGGER album_photos_context_insert AFTER INSERT ON album_photos BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER album_photos_context_update AFTER UPDATE OF photo_id, album_id ON album_photos BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER album_photos_context_delete AFTER DELETE ON album_photos BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;

CREATE TRIGGER photo_people_context_insert AFTER INSERT ON photo_people BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER photo_people_context_update AFTER UPDATE OF photo_id, person_id ON photo_people BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER photo_people_context_delete AFTER DELETE ON photo_people BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;

CREATE TRIGGER file_places_context_insert AFTER INSERT ON file_places BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM files WHERE file_id = new.file_id;
END;

CREATE TRIGGER file_places_context_update AFTER UPDATE OF file_id, file_revision, place_id ON file_places BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM files WHERE file_id = old.file_id
    UNION ALL SELECT photo_id FROM files WHERE file_id = new.file_id;
END;

CREATE TRIGGER file_places_context_delete AFTER DELETE ON file_places BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM files WHERE file_id = old.file_id;
END;

CREATE TRIGGER photo_place_overrides_context_insert AFTER INSERT ON photo_place_overrides BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER photo_place_overrides_context_update AFTER UPDATE OF photo_id, place_id ON photo_place_overrides BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER photo_place_overrides_context_delete AFTER DELETE ON photo_place_overrides BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;

CREATE TRIGGER corrections_context_insert AFTER INSERT ON corrections
WHEN new.field IN ('title', 'description') BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER corrections_context_update AFTER UPDATE OF photo_id, field, value_json ON corrections
WHEN old.field IN ('title', 'description') OR new.field IN ('title', 'description') BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER corrections_context_delete AFTER DELETE ON corrections
WHEN old.field IN ('title', 'description') BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;

CREATE TRIGGER albums_context_name AFTER UPDATE OF name ON albums BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM album_photos WHERE album_id = new.album_id;
END;

CREATE TRIGGER people_context_name AFTER UPDATE OF display_name ON people BEGIN
    INSERT INTO photo_context_dirty
    SELECT photo_id FROM photo_people WHERE person_id = new.person_id;
END;

CREATE TRIGGER places_context_name AFTER UPDATE OF label, region, locality ON places BEGIN
    INSERT INTO photo_context_dirty
    SELECT f.photo_id FROM file_places AS fp JOIN files AS f USING (file_id, file_revision)
    WHERE fp.place_id = new.place_id
    UNION ALL
    SELECT photo_id FROM photo_place_overrides WHERE place_id = new.place_id;
END;
