WITH refs AS (
    SELECT r.photo_id,c.person_id,(
        SELECT j.job_id FROM background_jobs j
        WHERE j.source_id=f.source_id AND j.operation='face-match'
          AND j.target_id=r.face_id AND j.configuration=?2
        ORDER BY j.target_revision DESC LIMIT 1
    ) AS job_id
    FROM confirmed_face_people c JOIN current_face_regions r USING(face_id)
    JOIN files f USING(file_id)
    JOIN face_embeddings e ON e.face_id=r.face_id AND e.generation=?2
), scores AS (
    SELECT target.face_id,ref.person_id,max(s.score) AS score
    FROM refs ref JOIN face_match_scores s USING(job_id)
    JOIN current_face_regions target ON target.face_id=s.face_id AND target.photo_id<>ref.photo_id
    JOIN face_embeddings q ON q.face_id=target.face_id AND q.generation=?2
    WHERE (?1 IS NULL OR target.face_id=?1)
      AND NOT EXISTS (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=target.face_id)
    GROUP BY target.face_id,ref.person_id
), ranked AS (
    SELECT face_id, person_id, score, lead(score) OVER (PARTITION BY face_id ORDER BY score DESC,person_id) AS runner_up,
           row_number() OVER (PARTITION BY face_id ORDER BY score DESC,person_id) AS rank
    FROM scores
)
SELECT ranked.person_id, people.display_name, r.photo_id, r.face_id, r.detection_index, f.relative_path
FROM ranked JOIN people USING (person_id)
JOIN current_face_regions r USING (face_id) JOIN files f ON f.file_id=r.file_id
WHERE rank=1 AND ranked.score>=?3 AND (runner_up IS NULL OR ranked.score-runner_up>=?4)
  -- Attendre les scores concurrents avant d'appliquer la marge entre personnes.
  AND NOT EXISTS (
      SELECT 1 FROM refs ref WHERE ref.photo_id<>r.photo_id AND NOT EXISTS (
          SELECT 1 FROM face_match_scores s WHERE s.job_id=ref.job_id AND s.face_id=r.face_id
      )
  )
  AND NOT EXISTS (SELECT 1 FROM rejected_face_people rejected WHERE rejected.face_id=ranked.face_id AND rejected.person_id=ranked.person_id)
ORDER BY people.display_name,ranked.person_id,r.photo_id,r.detection_index
