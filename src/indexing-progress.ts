const STATES = ["queued", "running", "paused", "waiting_source", "completed", "failed"] as const;
const STAGES = ["discovery", "reading", "thumbnails", "analysis"] as const;
const FIELDS = [
  "version", "job_id", "source_id", "sequence", "state", "stage", "completed", "failed", "total",
] as const;

export type IndexingProgress = Readonly<{
  version: 1;
  job_id: string;
  source_id: string;
  sequence: number;
  state: typeof STATES[number];
  stage: typeof STAGES[number];
  completed: number;
  failed: number;
  total: number | null;
}>;

function isId(value: unknown): value is string {
  return typeof value === "string" && value.length >= 1 && value.length <= 64
    && !/[^A-Za-z0-9_-]/u.test(value);
}

function isCount(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

export function isIndexingProgress(value: unknown): value is IndexingProgress {
  if (typeof value !== "object" || value === null
    || Object.keys(value).length !== FIELDS.length
    || !FIELDS.every((field) => Object.hasOwn(value, field))) {
    return false;
  }

  const { version, job_id, source_id, sequence, state, stage, completed, failed, total } =
    value as Record<typeof FIELDS[number], unknown>;
  return version === 1 && isId(job_id) && isId(source_id)
    && isCount(sequence) && sequence > 0
    && STATES.some((allowed) => state === allowed)
    && STAGES.some((allowed) => stage === allowed)
    && isCount(completed) && isCount(failed)
    && (total === null ? stage === "discovery" : isCount(total) && completed <= total - failed);
}

type Update =
  | { kind: "ignored" }
  | { kind: "updated"; snapshot: IndexingProgress }
  | { kind: "refresh"; snapshot: IndexingProgress };

export class IndexingProgressTracker {
  private readonly jobs = new Map<string, IndexingProgress>();

  /** After subscribing again, fetch get_job for each of these jobs. */
  trackedJobs(): string[] {
    return [...this.jobs.keys()];
  }

  /** Pass every full snapshot through the same monotonic per-job check. */
  accept(payload: unknown, origin: "event" | "get_job"): Update {
    if (!isIndexingProgress(payload)) {
      return { kind: "ignored" };
    }

    const previous = this.jobs.get(payload.job_id);
    if (previous && (payload.source_id !== previous.source_id || payload.sequence <= previous.sequence)) {
      return { kind: "ignored" };
    }

    const gap = origin === "event" && payload.sequence > (previous?.sequence ?? 0) + 1;
    const snapshot = Object.freeze({ ...payload });
    this.jobs.set(snapshot.job_id, snapshot);
    return { kind: gap ? "refresh" : "updated", snapshot };
  }
}
