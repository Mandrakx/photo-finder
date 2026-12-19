import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { scheduleDays } from '../schedule-days';
import type { IndexingProgress } from '../indexing-progress';
import type { IndexingView, JobControl } from '../indexing-monitor';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

const states: Record<IndexingProgress['state'], string> = {
  queued: 'En file d’attente',
  running: 'En cours',
  paused: 'En pause',
  waiting_source: 'En attente de la source',
  completed: 'Terminé',
  failed: 'En erreur',
};

const stages: Record<IndexingProgress['stage'], string> = {
  discovery: 'Découverte',
  reading: 'Lecture',
  thumbnails: 'Miniatures',
  analysis: 'Analyse IA',
};

const count = new Intl.NumberFormat('fr');
const percent = new Intl.NumberFormat('fr', { style: 'percent' });
type WaitCondition = (
  | { day: keyof typeof scheduleDays; time: string }
  | { reason: 'user_activity' | 'activity_unavailable' }
  | { reason: 'load_unavailable' | 'load_too_high_or_not_yet_stable'; resource: 'CPU' | 'GPU' }
);

type ScheduleWait = { job_ids: string[] } & WaitCondition;

function waitMessage(wait: WaitCondition) {
  if ('day' in wait) return `Hors créneau. Prochaine ouverture ${scheduleDays[wait.day].toLowerCase()} à ${wait.time}.`;
  switch (wait.reason) {
    case 'user_activity': return 'En attente de la durée d’inactivité réglée dans Performances.';
    case 'activity_unavailable': return 'Mesure d’inactivité indisponible. Vous pouvez choisir les plages horaires dans Performances.';
    case 'load_unavailable': return `Mesure de charge ${wait.resource} indisponible. Vous pouvez choisir les plages horaires dans Performances.`;
    case 'load_too_high_or_not_yet_stable': return `En attente d’une charge ${wait.resource} durablement faible.`;
  }
}

export function IndexingDashboard({ view, onControl, onReconnect }: {
  view: IndexingView;
  onControl: (command: JobControl, jobId: string) => void;
  onReconnect: () => void;
}) {
  const [groupWait, setGroupWait] = useState<WaitCondition | null>(null);
  const [waits, setWaits] = useState<ScheduleWait[]>([]);
  const [faceJobIds, setFaceJobIds] = useState<ReadonlySet<string>>(new Set());
  const unfinishedIds = view.jobs.filter((job) => job.state !== 'completed').map((job) => job.job_id).join(',');
  useEffect(() => {
    if (!unfinishedIds) return;
    let active = true;
    let retry: ReturnType<typeof setTimeout>;
    async function readFaceJobs() {
      try {
        const jobs = await invoke<IndexingProgress[]>('unfinished_face_jobs');
        if (active) setFaceJobIds(new Set(jobs.map((job) => job.job_id)));
      } catch {
        if (active) retry = setTimeout(readFaceJobs, 5000);
      }
    }
    void readFaceJobs();
    return () => { active = false; clearTimeout(retry); };
  }, [unfinishedIds]);
  const hasQueuedJobs = view.jobs.some((job) => job.state === 'queued');
  useEffect(() => {
    let active = true;
    let timer: ReturnType<typeof setTimeout>;
    async function refresh() {
      const [group, ...next] = await Promise.all([
        invoke<WaitCondition | null>('unknown_group_wait').catch(() => null),
        ...(hasQueuedJobs ? ['dispatched_job_wait', 'face_schedule_wait'] : []).map(
          (command) => invoke<ScheduleWait | null>(command).catch(() => null),
        ),
      ] as const);
      if (active) {
        setGroupWait(group);
        setWaits(next.filter((item): item is ScheduleWait => item !== null));
        timer = setTimeout(refresh, 5000);
      }
    }
    void refresh();
    return () => { active = false; clearTimeout(timer); };
  }, [hasQueuedJobs]);
  const sources = new Map<string, IndexingProgress[]>();
  for (const job of view.jobs) {
    const jobs = sources.get(job.source_id) ?? [];
    jobs.push(job);
    sources.set(job.source_id, jobs);
  }
  return (
    <div className="grid gap-5">
      {view.connectionFailed && (
        <div className="grid justify-items-start gap-2">
          <StatusMessage tone="error">Le suivi des travaux est indisponible.</StatusMessage>
          <ActionButton onClick={onReconnect}>Reconnecter le suivi</ActionButton>
        </div>
      )}
      {groupWait && (
        <section className="indexing-card grid gap-2 rounded-lg p-4" aria-labelledby="unknown-group-heading">
          <h2 className="font-semibold" id="unknown-group-heading">Regroupement des visages inconnus</h2>
          <p className="library-muted text-sm">{waitMessage(groupWait)}</p>
        </section>
      )}
      {!groupWait && !view.connectionFailed && sources.size === 0 && <p className="library-muted">Aucun travail suivi.</p>}
      {[...sources].map(([source, jobs]) => (
        <section key={source} className="grid gap-3" aria-labelledby={`source-${source}`}>
          <h2 className="break-all text-lg font-semibold" id={`source-${source}`}>Source {source}</h2>
          <ul className="grid gap-3">
            {jobs.map((job) => {
              const wait = waits.find((item) => item.job_ids.includes(job.job_id));
              const stage = stages[job.stage];
              const canResume = job.state === 'paused' || job.state === 'failed';
              const command = canResume ? 'resume_job' : 'pause_job';
              const processed = job.completed + job.failed;
              return (
                <li key={job.job_id} id={`job-${job.job_id}`} className="indexing-card grid gap-3 rounded-lg p-4">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <h3 className="font-semibold">{stage}</h3>
                    <span className="indexing-state rounded-full border px-3 py-1 text-sm font-medium"
                      data-state={job.state}>{states[job.state]}</span>
                  </div>
                  {job.state === 'queued' && wait && (
                    <p className="library-muted text-sm">
                      {waitMessage(wait)}
                    </p>
                  )}
                  {job.total !== null && job.total > 0 && (
                    <div className="flex items-center gap-3 tabular-nums">
                      <progress className="min-w-0" aria-label={`Progression de ${stage} pour ${source}`}
                        max={job.total} value={processed} />
                      <span className="library-muted shrink-0 text-sm" aria-hidden="true">
                        {percent.format(Math.floor(processed * 100 / job.total) / 100)}
                      </span>
                    </div>
                  )}
                  <div className="flex flex-wrap items-center justify-between gap-3">
                    <p className="library-muted text-sm tabular-nums">
                      {job.total === null
                        ? `${count.format(job.completed)} fichiers observés`
                        : `${count.format(job.completed)} / ${count.format(job.total)} réussis`}
                      {' · '}
                      <span className={job.failed > 0 ? 'font-semibold text-[var(--theme-error-text)]' : undefined}>
                        {count.format(job.failed)} en erreur
                      </span>
                    </p>
                    {job.state === 'queued' && wait && (
                      <ActionButton busy={view.pending.includes(job.job_id)}
                        onClick={() => onControl('run_scheduled_job_now', job.job_id)}>
                        Exécuter maintenant
                      </ActionButton>
                    )}
                    {job.state !== 'completed' && faceJobIds.has(job.job_id) && (
                      <ActionButton className="ml-auto" busy={view.pending.includes(job.job_id)}
                        onClick={() => onControl(command, job.job_id)}>
                        {canResume ? 'Reprendre' : 'Mettre en pause'}
                      </ActionButton>
                    )}
                  </div>
                  {view.failures.includes(job.job_id) && (
                    <StatusMessage tone="error">La demande a échoué. Vérifiez la source puis réessayez.</StatusMessage>
                  )}
                </li>
              );
            })}
          </ul>
        </section>
      ))}
    </div>
  );
}
