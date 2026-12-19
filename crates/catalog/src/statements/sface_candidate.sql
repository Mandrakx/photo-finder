WITH scores AS (
    SELECT target.face_id, c.person_id, max(sface_cosine(q.vector, e.vector)) AS score
    FROM current_face_regions target
    JOIN face_embeddings q INDEXED BY face_embeddings_by_generation ON q.face_id=target.face_id AND q.generation=?2
    JOIN confirmed_face_people c
    JOIN current_face_regions ref ON ref.face_id=c.face_id AND ref.photo_id<>target.photo_id
    JOIN face_embeddings e ON e.face_id=ref.face_id AND e.generation=q.generation
    WHERE (?1 IS NULL OR target.face_id=?1)
      AND NOT EXISTS (SELECT 1 FROM confirmed_face_people c0 WHERE c0.face_id=target.face_id)
    GROUP BY target.face_id,c.person_id
), ranked AS (
    SELECT face_id, person_id, score, lead(score) OVER (PARTITION BY face_id ORDER BY score DESC,person_id) AS runner_up,
           row_number() OVER (PARTITION BY face_id ORDER BY score DESC,person_id) AS rank
    FROM scores
)
SELECT ranked.person_id, people.display_name, r.photo_id, r.face_id, r.detection_index, f.relative_path
FROM ranked JOIN people USING (person_id)
JOIN current_face_regions r USING (face_id) JOIN files f ON f.file_id=r.file_id
WHERE rank=1 AND ranked.score>=?3 AND (runner_up IS NULL OR ranked.score-runner_up>=?4)
  AND NOT EXISTS (SELECT 1 FROM rejected_face_people rejected WHERE rejected.face_id=ranked.face_id AND rejected.person_id=ranked.person_id)
ORDER BY people.display_name,ranked.person_id,r.photo_id,r.detection_index
