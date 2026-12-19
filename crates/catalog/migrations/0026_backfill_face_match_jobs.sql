-- Les confirmations antérieures au producteur transactionnel n'ont pas de demande.
WITH generation(id) AS (
    VALUES ('yunet-2023mar/sface-2021dec/0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79/opencv-alignCrop-bgr-v1')
)
INSERT INTO background_jobs
    (job_id, source_id, operation, target_id, target_revision, configuration)
SELECT lower(hex(randomblob(16))), f.source_id, 'face-match', r.face_id,
       p.annotation_revision, generation.id
FROM confirmed_face_people c
JOIN current_face_regions r USING (face_id)
JOIN files f USING (file_id)
JOIN photos p ON p.photo_id = r.photo_id
CROSS JOIN generation
WHERE NOT EXISTS (
    -- Une autre annotation de la photo peut avoir fait avancer sa révision.
    SELECT 1 FROM background_jobs j
    WHERE j.source_id = f.source_id AND j.operation = 'face-match'
      AND j.target_id = r.face_id AND j.configuration = generation.id
);
