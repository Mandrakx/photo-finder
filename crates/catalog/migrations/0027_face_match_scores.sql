CREATE TABLE face_match_scores (
    job_id TEXT NOT NULL REFERENCES background_jobs(job_id) ON DELETE CASCADE,
    face_id TEXT NOT NULL REFERENCES face_regions(face_id) ON DELETE CASCADE,
    score REAL NOT NULL,
    PRIMARY KEY (job_id, face_id)
) STRICT;
