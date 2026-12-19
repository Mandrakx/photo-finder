-- The grant expires on the next checkpoint, including a manual pause.
ALTER TABLE background_jobs ADD COLUMN run_now_sequence INTEGER;
CREATE INDEX queued_face_run_now ON background_jobs(job_id)
    WHERE operation='faces' AND state='queued' AND run_now_sequence=sequence;
