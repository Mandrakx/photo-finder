DROP INDEX queued_face_run_now;
CREATE INDEX queued_scheduled_run_now ON background_jobs(operation, job_id)
    WHERE state='queued' AND run_now_sequence=sequence;
