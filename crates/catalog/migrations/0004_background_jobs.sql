CREATE TABLE background_jobs (
    job_id TEXT PRIMARY KEY CHECK (
        length(job_id) BETWEEN 1 AND 64 AND instr(job_id, char(0)) = 0
        AND job_id NOT GLOB '*[^A-Za-z0-9_-]*'
    ),
    source_id TEXT NOT NULL REFERENCES sources (source_id) CHECK (
        length(source_id) BETWEEN 1 AND 64 AND instr(source_id, char(0)) = 0
        AND source_id NOT GLOB '*[^A-Za-z0-9_-]*'
    ),
    operation TEXT NOT NULL CHECK (length(operation) > 0),
    target_id TEXT NOT NULL CHECK (length(target_id) > 0),
    target_revision INTEGER NOT NULL CHECK (target_revision >= 0),
    configuration TEXT NOT NULL CHECK (length(configuration) > 0),
    sequence INTEGER NOT NULL DEFAULT 1 CHECK (sequence BETWEEN 1 AND 9007199254740991),
    attempts INTEGER NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    state TEXT NOT NULL DEFAULT 'queued'
        CHECK (state IN ('queued', 'running', 'paused', 'waiting_source', 'completed', 'failed')),
    stage TEXT NOT NULL DEFAULT 'discovery'
        CHECK (stage IN ('discovery', 'reading', 'thumbnails', 'analysis')),
    completed INTEGER NOT NULL DEFAULT 0 CHECK (completed BETWEEN 0 AND 9007199254740991),
    failed INTEGER NOT NULL DEFAULT 0 CHECK (failed BETWEEN 0 AND 9007199254740991),
    total INTEGER CHECK (total BETWEEN 0 AND 9007199254740991 AND completed + failed <= total),
    CHECK (total IS NOT NULL OR stage = 'discovery'),
    UNIQUE (source_id, operation, target_id, target_revision, configuration)
) STRICT;

CREATE INDEX background_jobs_by_state ON background_jobs (state, job_id);
