import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState, type FormEvent } from 'react';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

type ScheduleWindow = { day: string; start: string; end: string };
type Schedule = { enabled: boolean; windows: ScheduleWindow[] };

const days = [
  ['Mon', 'Lundi'], ['Tue', 'Mardi'], ['Wed', 'Mercredi'], ['Thu', 'Jeudi'],
  ['Fri', 'Vendredi'], ['Sat', 'Samedi'], ['Sun', 'Dimanche'],
];
const firstWindow = { day: 'Mon', start: '22:00', end: '07:00' };

export function PerformanceSettings() {
  const [draft, setDraft] = useState<Schedule>();
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    let active = true;
    invoke<Schedule>('background_schedule').then(
      (settings) => { if (active) setDraft(settings); },
      () => { if (active) setError('Impossible de lire les horaires du profil.'); },
    );
    return () => { active = false; };
  }, []);

  function edit(next: Schedule) {
    setDraft(next);
    setSaved(false);
    setError('');
  }

  function updateWindow(index: number, patch: Partial<ScheduleWindow>) {
    if (draft) edit({ ...draft, windows: draft.windows.map((w, i) => i === index ? { ...w, ...patch } : w) });
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!draft || saving) return;
    if (draft.enabled && draft.windows.some((w) => w.start === w.end)) {
      setError('Choisissez deux heures différentes pour chaque plage.');
      return;
    }
    setSaving(true);
    setError('');
    try {
      const result = await invoke<Schedule>('save_background_schedule', {
        enabled: draft.enabled, windows: draft.enabled ? draft.windows : null,
      });
      setDraft(result);
      setSaved(true);
    } catch {
      setError('Impossible d’enregistrer les horaires du profil.');
    } finally {
      setSaving(false);
    }
  }

  return (
    <section className="settings-card grid gap-3" aria-labelledby="performance-title">
      <h2 id="performance-title" className="font-semibold">Performances</h2>
      {draft ? <form onSubmit={save}>
        <fieldset disabled={saving} className="grid justify-items-start gap-3">
          <label><input type="checkbox" checked={draft.enabled} onChange={(event) => {
            const enabled = event.target.checked;
            edit({ enabled, windows: enabled && !draft.windows.length ? [firstWindow] : draft.windows });
          }} /> Limiter les analyses de visages aux plages horaires</label>
          {draft.enabled && <>
            <p>Les horaires sont locaux. Une plage peut se terminer le lendemain.</p>
            {draft.windows.map((w, i) => (
              <fieldset key={i} className="flex flex-wrap items-end gap-3">
                <legend>Plage {i + 1}</legend>
                <label>Jour <select value={w.day} onChange={(e) => updateWindow(i, { day: e.target.value })}>
                  {days.map(([value, name]) => <option key={value} value={value}>{name}</option>)}
                </select></label>
                <label>Début <input type="time" required value={w.start} onChange={(e) => updateWindow(i, { start: e.target.value })} /></label>
                <label>Fin <input type="time" required value={w.end} onChange={(e) => updateWindow(i, { end: e.target.value })} /></label>
                <ActionButton size="sm" disabled={draft.windows.length === 1}
                  onClick={() => edit({ ...draft, windows: draft.windows.filter((_, n) => n !== i) })}>Retirer la plage {i + 1}</ActionButton>
              </fieldset>
            ))}
            <ActionButton onClick={() => edit({ ...draft, windows: [...draft.windows, firstWindow] })}>Ajouter une plage</ActionButton>
          </>}
          <ActionButton type="submit" busy={saving}>Enregistrer les horaires</ActionButton>
        </fieldset>
      </form> : !error && <StatusMessage tone="pending">Lecture des horaires…</StatusMessage>}
      {error && <StatusMessage tone="error" role="alert">{error}</StatusMessage>}
      {saved && <StatusMessage tone="success">Horaires enregistrés.</StatusMessage>}
    </section>
  );
}
