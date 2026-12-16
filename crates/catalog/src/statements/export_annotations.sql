SELECT 'manual' AS provenance, field, value_json FROM main.corrections WHERE photo_id = ?1
UNION ALL
SELECT 'manual', 'region', json_object(
    'file_id', f.file_id, 'content_id', f.content_id, 'ordinal', r.ordinal,
    'x', r.x, 'y', r.y, 'width', r.width, 'height', r.height, 'note', r.note
)
FROM main.files AS f JOIN main.photo_region_notes AS r USING (file_id, content_id)
WHERE f.photo_id = ?1
UNION ALL
SELECT 'manual', 'album', json_object('id', a.album_id, 'name', a.name)
FROM main.album_photos AS ap JOIN main.albums AS a USING (album_id)
WHERE ap.photo_id = ?1
UNION ALL
SELECT 'confirmed', 'person', json_object('id', p.person_id, 'name', p.display_name)
FROM main.photo_people AS pp JOIN main.people AS p USING (person_id)
WHERE pp.photo_id = ?1
UNION ALL
SELECT 'manual', 'place', json_object('id', p.place_id, 'label', p.label)
FROM main.photo_place_overrides AS o LEFT JOIN main.places AS p USING (place_id)
WHERE o.photo_id = ?1
UNION ALL
SELECT 'imported', 'metadata', json_object(
    'file_id', f.file_id, 'captured_at', m.captured_at,
    'title', json_extract(m.extracted_json, '$.title'),
    'description', json_extract(m.extracted_json, '$.description'),
    'keywords', json_extract(m.extracted_json, '$.keywords')
)
FROM main.files AS f JOIN main.file_metadata AS m USING (file_id, file_revision)
WHERE f.photo_id = ?1
UNION ALL
SELECT 'suggested', 'keywords', json_object(
    'model_id', a.model_id, 'model_version', a.model_version, 'kind', a.kind,
    'values', json_extract(a.payload_json, '$.keywords')
)
FROM main.analyses AS a
WHERE a.content_id IN (SELECT content_id FROM main.files WHERE photo_id = ?1)
  AND json_type(a.payload_json, '$.keywords') IN ('text', 'array')
ORDER BY 1, 2, 3;
