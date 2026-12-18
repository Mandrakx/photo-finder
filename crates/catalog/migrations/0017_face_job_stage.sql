UPDATE background_jobs
SET stage = 'analysis', total = coalesce(total, 1), sequence = sequence + 1
WHERE operation = 'faces' AND stage = 'discovery';
