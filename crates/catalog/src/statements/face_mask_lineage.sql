-- Une correction explicite et ses reports successifs sur la révision affichée.
WITH RECURSIVE mask_lineage(root_id, face_id, model_id, model_version) AS (
    SELECT r.face_id, r.face_id, r.model_id, r.model_version
    FROM current_face_regions r JOIN hidden_face_regions h USING(face_id)
    WHERE r.photo_id = ?1 AND r.model_id <> 'manual' AND h.prior_face_id IS NULL
    UNION ALL
    SELECT parent.root_id, r.face_id, r.model_id, r.model_version
    FROM mask_lineage parent
    JOIN hidden_face_regions h ON h.prior_face_id = parent.face_id
    JOIN current_face_regions r ON r.face_id = h.face_id
    WHERE r.photo_id = ?1
)
