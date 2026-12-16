-- La galerie, la fiche et le contrôle de disponibilité choisissent le même fichier.
CREATE VIEW gallery_primary_file AS
SELECT p.photo_id,f.file_id,f.source_id,f.relative_path,f.file_revision
FROM visible_photos p
LEFT JOIN files f ON f.file_id=(
    SELECT ff.file_id FROM files ff WHERE ff.photo_id=p.photo_id ORDER BY ff.file_id LIMIT 1
);

-- La vue de contexte historique conserve les corrections et exclusions déjà en vigueur.
CREATE VIEW gallery_context_source AS
SELECT c.photo_id, trim(c.context_text || ' ' || coalesce((
    SELECT group_concat(value, ' ')
    FROM files f JOIN file_metadata m USING(file_id,file_revision)
    JOIN json_each(m.extracted_json) AS tag
    WHERE f.photo_id = c.photo_id AND tag.key IN ('make','model') AND tag.type = 'text'
), '')) AS context_text
FROM photo_context_text_source c;

-- Même clé que PhotoKeywords::effective. Les propositions automatiques restent distinctes.
CREATE VIEW gallery_keyword_source AS
SELECT c.photo_id, catalog_keyword_key(item.value) AS label_key, item.value AS label,
       0 AS priority, '' AS file_id, coalesce(item.key,0) AS ordinal
FROM corrections c JOIN json_each(c.value_json) AS item
WHERE c.field='keywords' AND json_type(c.value_json) IN ('array','text') AND item.type='text'
UNION ALL
SELECT f.photo_id, catalog_keyword_key(item.value), item.value, 1, f.file_id, coalesce(item.key,0)
FROM files f JOIN file_metadata m USING(file_id,file_revision)
JOIN json_each(m.extracted_json,'$.keywords') AS item
WHERE json_type(m.extracted_json,'$.keywords') IN ('array','text') AND item.type='text'
  AND NOT EXISTS (
    SELECT 1 FROM corrections c JOIN json_each(c.value_json) AS skip
    WHERE c.photo_id=f.photo_id AND c.field='keyword_exclusions'
      AND json_type(c.value_json) IN ('array','text') AND skip.type='text'
      AND catalog_keyword_key(skip.value)=catalog_keyword_key(item.value)
  );

CREATE TABLE gallery_keywords (
    photo_id TEXT NOT NULL REFERENCES photos(photo_id) ON DELETE CASCADE,
    label_key TEXT NOT NULL,
    label TEXT NOT NULL,
    priority INTEGER NOT NULL,
    file_id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    PRIMARY KEY(photo_id,label_key)
) STRICT, WITHOUT ROWID;

CREATE INDEX gallery_keywords_by_key ON gallery_keywords(label_key,photo_id);

INSERT INTO gallery_keywords
SELECT * FROM gallery_keyword_source WHERE label_key <> ''
ORDER BY priority,file_id,ordinal
ON CONFLICT(photo_id,label_key) DO NOTHING;

UPDATE photo_annotation_text
SET context_text = (
    SELECT context_text FROM gallery_context_source WHERE photo_id=photo_annotation_text.photo_id
);

CREATE TRIGGER gallery_manual_keywords_insert AFTER INSERT ON corrections
WHEN new.field='keywords' BEGIN
    INSERT INTO photo_context_dirty VALUES(new.photo_id);
END;

CREATE TRIGGER gallery_manual_keywords_update AFTER UPDATE OF field,value_json,photo_id ON corrections
WHEN new.field='keywords' OR old.field='keywords' BEGIN
    INSERT INTO photo_context_dirty VALUES(old.photo_id),(new.photo_id);
END;

CREATE TRIGGER gallery_manual_keywords_delete AFTER DELETE ON corrections
WHEN old.field='keywords' BEGIN
    INSERT INTO photo_context_dirty VALUES(old.photo_id);
END;
