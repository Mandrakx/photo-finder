-- Rattrapage des détections présentes avant la mise en file automatique.
WITH generation(id) AS (
    VALUES ('yunet-2023mar/sface-2021dec/0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79/opencv-alignCrop-bgr-v1')
), points(name) AS (
    VALUES ('right_eye'), ('left_eye'), ('nose'), ('right_mouth'), ('left_mouth')
), candidates AS (
    SELECT f.source_id, r.file_id, r.file_revision, generation.id,
           a.payload_json -> ('$.faces[' || r.detection_index || '].landmarks') AS landmarks
    FROM current_face_regions r
    JOIN files f USING (file_id)
    JOIN analyses a ON a.content_id = r.content_id AND a.kind = 'faces'
        AND a.model_id = r.model_id AND a.model_version = r.model_version
    CROSS JOIN generation
    WHERE r.model_id = 'yunet' AND r.model_version = '2023mar'
      AND NOT EXISTS (SELECT 1 FROM face_embeddings e
                      WHERE e.face_id = r.face_id AND e.generation = generation.id)
)
INSERT INTO background_jobs
    (job_id, source_id, operation, target_id, target_revision, configuration, stage, total)
SELECT lower(hex(randomblob(16))), source_id, 'sface', file_id, file_revision, id, 'analysis', count(*)
FROM candidates
WHERE NOT EXISTS (
    SELECT 1 FROM points
    WHERE coalesce(json_type(landmarks, '$.' || name || '.x'), '') NOT IN ('real', 'integer')
       OR coalesce(json_type(landmarks, '$.' || name || '.y'), '') NOT IN ('real', 'integer')
)
GROUP BY source_id, file_id, file_revision, id
ON CONFLICT (source_id, operation, target_id, target_revision, configuration) DO NOTHING;
