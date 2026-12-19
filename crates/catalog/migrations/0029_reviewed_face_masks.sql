ALTER TABLE hidden_face_regions ADD COLUMN prior_face_id TEXT
    REFERENCES hidden_face_regions(face_id) ON DELETE SET NULL;
CREATE INDEX hidden_face_regions_prior ON hidden_face_regions(prior_face_id)
    WHERE prior_face_id IS NOT NULL;
