INSERT INTO photo_annotation_text (photo_id, text_value, context_text)
SELECT c.photo_id, a.text_value, c.context_text
FROM photo_context_text_source AS c JOIN photo_annotation_text_source AS a USING (photo_id)
WHERE c.photo_id IN (SELECT photo_id FROM photo_context_dirty)
ON CONFLICT (photo_id) DO UPDATE SET context_text = excluded.context_text;

DELETE FROM photo_context_dirty;
