import { IndexingProgressTracker, isIndexingProgress, type IndexingProgress } from './indexing-progress.ts';
import type { Request } from './frontend-contract.ts';

type JobCommand = 'get_job' | 'pause_job' | 'resume_job' | 'run_scheduled_job_now';
type Unsubscribe = () => void | Promise<void>;
export type JobControl = Exclude<JobCommand, 'get_job'>;
export type IndexingTransport = {
  unfinished: () => Promise<unknown[]>;
  subscribe: (receive: (payload: unknown) => void) => Promise<Unsubscribe>;
  request: (command: JobCommand, request: Request<{ job_id: string }>) => Promise<unknown>;
};
export type IndexingView = {
  jobs: readonly IndexingProgress[];
  pending: readonly string[];
  failures: readonly string[];
  connectionFailed: boolean;
};

export function createIndexingMonitor(transport: IndexingTransport, publish: (view: IndexingView) => void) {
  const tracker = new IndexingProgressTracker();
  const jobs = new Map<string, IndexingProgress>();
  const pending = new Set<string>();
  const failures = new Set<string>();
  let connectionFailed = false;
  let generation = 0;
  let unlisten: Unsubscribe | undefined;

  function report() {
    publish({ jobs: [...jobs.values()], pending: [...pending], failures: [...failures], connectionFailed });
  }

  function accept(payload: unknown, origin: 'event' | 'get_job', active: number) {
    if (active !== generation) return;
    const update = tracker.accept(payload, origin);
    if (update.kind === 'ignored') return;
    jobs.set(update.snapshot.job_id, update.snapshot);
    report();
    if (update.kind === 'refresh') void refreshJob(update.snapshot.job_id, active);
  }

  async function readJob(command: JobCommand, jobId: string, active: number) {
    const id = crypto.randomUUID();
    const reply = await transport.request(command, { version: 1, id, params: { job_id: jobId } });
    if (active !== generation) return;
    if (typeof reply !== 'object' || reply === null || !('id' in reply) || reply.id !== id
      || !('version' in reply) || reply.version !== 1 || 'error' in reply
      || !('result' in reply) || !isIndexingProgress(reply.result) || reply.result.job_id !== jobId) {
      throw new Error('Invalid indexing response');
    }
    accept(reply.result, 'get_job', active);
  }

  async function refreshJob(jobId: string, active: number) {
    try {
      await readJob('get_job', jobId, active);
      if (active === generation && failures.delete(jobId)) report();
    } catch {
      if (active === generation) {
        failures.add(jobId);
        report();
      }
    }
  }

  function disconnect() {
    generation += 1;
    if (unlisten) release(unlisten);
    unlisten = undefined;
    pending.clear();
  }

  async function connect() {
    disconnect();
    const active = generation;
    try {
      const unsubscribe = await transport.subscribe((payload) => accept(payload, 'event', active));
      if (active !== generation) {
        release(unsubscribe);
        return;
      }
      unlisten = unsubscribe;
      connectionFailed = false;
      report();
      await Promise.all([
        ...tracker.trackedJobs().map((jobId) => refreshJob(jobId, active)),
        transport.unfinished().then((snapshots) => {
          for (const snapshot of snapshots) accept(snapshot, 'get_job', active);
        }),
      ]);
    } catch {
      if (active === generation) {
        connectionFailed = true;
        report();
      }
    }
  }

  async function control(command: JobControl, jobId: string) {
    if (!jobs.has(jobId) || pending.has(jobId)) return;
    const active = generation;
    pending.add(jobId);
    failures.delete(jobId);
    report();
    try {
      await readJob(command, jobId, active);
    } catch {
      if (active === generation) failures.add(jobId);
    } finally {
      if (active === generation) {
        pending.delete(jobId);
        report();
      }
    }
  }

  return { connect, disconnect, control };
}

function release(unsubscribe: Unsubscribe) {
  try {
    void Promise.resolve(unsubscribe()).catch(() => undefined);
  } catch {
    // The generation check also ignores callbacks from a disconnected listener.
  }
}
