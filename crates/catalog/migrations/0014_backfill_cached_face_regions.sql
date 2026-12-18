-- Rattraper les copies cataloguées en v13 après la première analyse.
INSERT INTO face_regions (photo_id, file_id, file_revision, content_id, model_id,
                          model_version, detection_index, x, y, width, height, score)
SELECT f.photo_id, f.file_id, f.file_revision, f.content_id, a.model_id, a.model_version,
       box.key, box.value ->> '$.x', box.value ->> '$.y', box.value ->> '$.width',
       box.value ->> '$.height', box.value ->> '$.score'
FROM analyses AS a
JOIN files AS f USING (content_id)
JOIN json_each(a.payload_json, '$.faces') AS box
WHERE a.kind = 'faces' AND a.model_id = 'yunet' AND a.model_version = '2023mar'
ON CONFLICT (photo_id, file_id, file_revision, content_id, model_id, model_version, detection_index)
DO NOTHING;
