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

export function IndexingDashboard({ view, onControl, onReconnect }: {
  view: IndexingView;
  onControl: (command: JobControl, jobId: string) => void;
  onReconnect: () => void;
}) {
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
      {!view.connectionFailed && sources.size === 0 && <p className="library-muted">Aucun travail suivi.</p>}
      {[...sources].map(([source, jobs]) => (
        <section key={source} className="grid gap-3" aria-labelledby={`source-${source}`}>
          <h2 className="break-all text-lg font-semibold" id={`source-${source}`}>Source {source}</h2>
          <ul className="grid gap-3">
            {jobs.map((job) => {
              const stage = stages[job.stage];
              const canResume = job.state === 'paused' || job.state === 'failed';
              const command = canResume ? 'resume_job' : 'pause_job';
              return (
                <li key={job.job_id} className="indexing-card grid justify-items-start gap-2 rounded-md p-4">
                  <p className="font-medium">{stage} · {states[job.state]}</p>
                  {job.total === null ? (
                    <p>{count.format(job.completed)} fichiers observés</p>
                  ) : (
                    <p>{count.format(job.completed)} réussis sur {count.format(job.total)}</p>
                  )}
                  {job.total !== null && job.total > 0 && (
                    <progress aria-label={`Progression de ${stage} pour ${source}`}
                      max={job.total} value={job.completed + job.failed} />
                  )}
                  <p>{count.format(job.failed)} en erreur</p>
                  {view.failures.includes(job.job_id) && (
                    <StatusMessage tone="error">La demande a échoué. Vérifiez la source puis réessayez.</StatusMessage>
                  )}
                  {job.state !== 'completed' && (
                    <ActionButton busy={view.pending.includes(job.job_id)} onClick={() => onControl(command, job.job_id)}>
                      {canResume ? 'Reprendre' : 'Mettre en pause'}
                    </ActionButton>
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
