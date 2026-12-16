CREATE TABLE photo_annotation_text (
    document_id INTEGER PRIMARY KEY,
    photo_id TEXT NOT NULL UNIQUE REFERENCES photos (photo_id) ON DELETE CASCADE ON UPDATE CASCADE,
    text_value TEXT NOT NULL
) STRICT;

CREATE VIRTUAL TABLE photo_annotation_fts USING fts5(
    text_value,
    content = 'photo_annotation_text',
    content_rowid = 'document_id',
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE VIEW photo_annotation_text_source AS
SELECT p.photo_id, coalesce((
    SELECT group_concat(part, ' ')
    FROM (
        SELECT v.value AS part
        FROM corrections AS c, json_each(c.value_json) AS v
        WHERE c.photo_id = p.photo_id
            AND c.field IN ('title', 'description', 'keywords')
            AND v.type = 'text'
            AND json_type(c.value_json) IN ('text', 'array')
        ORDER BY c.field, v.key
    )
), '') AS text_value
FROM photos AS p;

CREATE TRIGGER photo_annotation_text_fts_insert AFTER INSERT ON photo_annotation_text BEGIN
    INSERT INTO photo_annotation_fts (rowid, text_value) VALUES (new.document_id, new.text_value);
END;

CREATE TRIGGER photo_annotation_text_fts_delete AFTER DELETE ON photo_annotation_text BEGIN
    INSERT INTO photo_annotation_fts (photo_annotation_fts, rowid, text_value)
    VALUES ('delete', old.document_id, old.text_value);
END;

CREATE TRIGGER photo_annotation_text_fts_update AFTER UPDATE OF text_value ON photo_annotation_text
WHEN new.text_value <> old.text_value BEGIN
    INSERT INTO photo_annotation_fts (photo_annotation_fts, rowid, text_value)
    VALUES ('delete', old.document_id, old.text_value);
    INSERT INTO photo_annotation_fts (rowid, text_value) VALUES (new.document_id, new.text_value);
END;

INSERT INTO photo_annotation_text (photo_id, text_value)
SELECT photo_id, text_value FROM photo_annotation_text_source
WHERE photo_id IN (
    SELECT photo_id FROM corrections WHERE field IN ('title', 'description', 'keywords')
);

CREATE TRIGGER corrections_annotation_text_insert AFTER INSERT ON corrections
WHEN new.field IN ('title', 'description', 'keywords') BEGIN
    INSERT INTO photo_annotation_text (photo_id, text_value)
    VALUES (new.photo_id, coalesce(
        (SELECT text_value FROM photo_annotation_text_source WHERE photo_id = new.photo_id), ''
    ))
    ON CONFLICT (photo_id) DO UPDATE SET text_value = excluded.text_value;
END;

CREATE TRIGGER corrections_annotation_text_update AFTER UPDATE OF field, photo_id, value_json ON corrections
WHEN old.field IN ('title', 'description', 'keywords') OR new.field IN ('title', 'description', 'keywords') BEGIN
    UPDATE photo_annotation_text
    SET text_value = coalesce(
        (SELECT text_value FROM photo_annotation_text_source WHERE photo_id = old.photo_id), ''
    )
    WHERE photo_id = old.photo_id AND old.photo_id <> new.photo_id;

    INSERT INTO photo_annotation_text (photo_id, text_value)
    VALUES (new.photo_id, coalesce(
        (SELECT text_value FROM photo_annotation_text_source WHERE photo_id = new.photo_id), ''
    ))
    ON CONFLICT (photo_id) DO UPDATE SET text_value = excluded.text_value;
END;

CREATE TRIGGER corrections_annotation_text_delete AFTER DELETE ON corrections
WHEN old.field IN ('title', 'description', 'keywords') BEGIN
    UPDATE photo_annotation_text
    SET text_value = coalesce(
        (SELECT text_value FROM photo_annotation_text_source WHERE photo_id = old.photo_id), ''
    )
    WHERE photo_id = old.photo_id;
END;
