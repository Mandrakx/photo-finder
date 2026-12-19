WITH scores AS (
    SELECT c.person_id, max(sface_cosine(q.vector, e.vector)) AS score
    FROM current_face_regions target
    JOIN face_embeddings q ON q.face_id=target.face_id AND q.generation=?2
    JOIN confirmed_face_people c
    JOIN current_face_regions ref ON ref.face_id=c.face_id AND ref.photo_id<>target.photo_id
    JOIN face_embeddings e ON e.face_id=ref.face_id AND e.generation=q.generation
    WHERE target.face_id=?1
      AND NOT EXISTS (SELECT 1 FROM confirmed_face_people WHERE face_id=?1)
    GROUP BY c.person_id
), ranked AS (
    SELECT person_id, score, lead(score) OVER (ORDER BY score DESC,person_id) AS runner_up,
           row_number() OVER (ORDER BY score DESC,person_id) AS rank
    FROM scores
)
SELECT ranked.person_id, people.display_name FROM ranked JOIN people USING (person_id)
WHERE rank=1 AND score>=?3 AND (runner_up IS NULL OR score-runner_up>=?4)
  AND NOT EXISTS (SELECT 1 FROM rejected_face_people r WHERE r.face_id=?1 AND r.person_id=ranked.person_id)
