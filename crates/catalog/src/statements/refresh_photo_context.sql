INSERT INTO photo_annotation_text (photo_id, text_value, context_text)
SELECT c.photo_id, a.text_value, c.context_text
FROM gallery_context_source AS c JOIN photo_annotation_text_source AS a USING (photo_id)
WHERE c.photo_id IN (SELECT photo_id FROM photo_context_dirty)
ON CONFLICT (photo_id) DO UPDATE SET context_text = excluded.context_text;

DELETE FROM gallery_keywords WHERE photo_id IN (SELECT photo_id FROM photo_context_dirty);

INSERT INTO gallery_keywords
SELECT * FROM gallery_keyword_source
WHERE photo_id IN (SELECT photo_id FROM photo_context_dirty) AND label_key <> ''
ORDER BY priority,file_id,ordinal
ON CONFLICT(photo_id,label_key) DO NOTHING;

DELETE FROM photo_context_dirty;
