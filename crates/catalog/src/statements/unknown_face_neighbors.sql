WITH unknowns AS MATERIALIZED (
    SELECT r.face_id, r.photo_id, e.vector
    FROM current_face_regions r
    LEFT JOIN face_embeddings e ON e.face_id=r.face_id AND e.generation=?2
    WHERE r.face_id IN (SELECT value FROM json_each(?1))
      AND NOT EXISTS (SELECT 1 FROM confirmed_face_people c WHERE c.face_id=r.face_id)
), scores AS MATERIALIZED (
    SELECT a.face_id, b.face_id AS other, sface_cosine(a.vector,b.vector) AS score
    FROM unknowns a JOIN unknowns b ON a.photo_id<>b.photo_id AND a.face_id<b.face_id
    WHERE a.vector IS NOT NULL AND b.vector IS NOT NULL
      AND NOT EXISTS (SELECT 1 FROM face_separations s
                      WHERE s.first_face_id=a.face_id AND s.second_face_id=b.face_id)
), directed AS (
    SELECT face_id, other, score FROM scores WHERE score>=?3
    UNION ALL
    SELECT other, face_id, score FROM scores WHERE score>=?3
), ranked AS (
    SELECT *, row_number() OVER (PARTITION BY face_id ORDER BY score DESC,other) AS rank
    FROM directed
)
SELECT u.face_id, r.other, r.score FROM unknowns u
LEFT JOIN ranked r ON r.face_id=u.face_id AND r.rank<=8
ORDER BY u.face_id,r.rank
