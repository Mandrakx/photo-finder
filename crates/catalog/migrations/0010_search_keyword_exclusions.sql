DROP VIEW photo_context_text_source;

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
          AND (field.key <> 'keywords' OR NOT EXISTS (
              SELECT 1 FROM corrections AS c JOIN json_each(c.value_json) AS excluded
              WHERE c.photo_id = p.photo_id AND c.field = 'keyword_exclusions'
                AND excluded.type = 'text'
                AND catalog_keyword_key(excluded.value) = catalog_keyword_key(v.value)
          ))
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

UPDATE photo_annotation_text
SET context_text = (
    SELECT context_text FROM photo_context_text_source WHERE photo_id = photo_annotation_text.photo_id
);

DROP TRIGGER corrections_context_insert;
DROP TRIGGER corrections_context_update;
DROP TRIGGER corrections_context_delete;

CREATE TRIGGER corrections_context_insert AFTER INSERT ON corrections
WHEN new.field IN ('title', 'description', 'keyword_exclusions') BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER corrections_context_update AFTER UPDATE OF photo_id, field, value_json ON corrections
WHEN old.field IN ('title', 'description', 'keyword_exclusions') OR new.field IN ('title', 'description', 'keyword_exclusions') BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER corrections_context_delete AFTER DELETE ON corrections
WHEN old.field IN ('title', 'description', 'keyword_exclusions') BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;

DROP TRIGGER corrections_context_insert;
DROP TRIGGER corrections_context_update;
DROP TRIGGER corrections_context_delete;

CREATE TRIGGER corrections_context_insert AFTER INSERT ON corrections
WHEN new.field IN ('title', 'description', 'keyword_exclusions') BEGIN
    INSERT INTO photo_context_dirty
    SELECT new.photo_id;
END;

CREATE TRIGGER corrections_context_update AFTER UPDATE OF photo_id, field, value_json ON corrections
WHEN old.field IN ('title', 'description', 'keyword_exclusions') OR new.field IN ('title', 'description', 'keyword_exclusions') BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id
    UNION ALL SELECT new.photo_id;
END;

CREATE TRIGGER corrections_context_delete AFTER DELETE ON corrections
WHEN old.field IN ('title', 'description', 'keyword_exclusions') BEGIN
    INSERT INTO photo_context_dirty
    SELECT old.photo_id;
END;
