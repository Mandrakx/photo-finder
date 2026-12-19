import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState, type FormEvent } from 'react';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';
import { scheduleDays } from '../schedule-days';

type ScheduleWindow = { day: string; start: string; end: string };
type LowUsage = typeof initialUsage;
type Schedule = { planningEnabled?: boolean; enabled: boolean; windows: ScheduleWindow[]; lowUsage?: LowUsage };

const initialUsage = {
  enabled: false, idleSeconds: 300, cpuResume: 20, cpuSuspend: 40, gpuResume: 10, gpuSuspend: 30,
};
const usageFields = [
  ['idleSeconds', 'Durée d’inactivité (secondes)'],
  ['cpuResume', 'Seuil de reprise CPU (%)'],
  ['cpuSuspend', 'Seuil de suspension CPU (%)'],
  ['gpuResume', 'Seuil de reprise GPU (%)'],
  ['gpuSuspend', 'Seuil de suspension GPU (%)'],
] as const;

const firstWindow = { day: 'Mon', start: '22:00', end: '07:00' };

export function PerformanceSettings() {
  const [draft, setDraft] = useState<Schedule>();
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    let active = true;
    invoke<Schedule>('background_schedule').then(
      (settings) => {
        if (active) setDraft({
          ...settings, planningEnabled: settings.planningEnabled ?? Boolean(settings.enabled || settings.lowUsage?.enabled),
        });
      },
      () => { if (active) setError('Impossible de lire les réglages de performances du profil.'); },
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

  const usage = draft?.lowUsage ?? initialUsage;

  const planning = draft?.planningEnabled ?? false;

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!draft || saving) return;
    if (planning && !draft.enabled && !usage.enabled) {
      setError('Choisissez une condition de planification.');
      return;
    }
    if (draft.enabled && draft.windows.some((w) => w.start === w.end)) {
      setError('Choisissez deux heures différentes pour chaque plage.');
      return;
    }
    if (usage.cpuResume >= usage.cpuSuspend || usage.gpuResume >= usage.gpuSuspend) {
      setError('Pour chaque processeur, le seuil de reprise doit être inférieur au seuil de suspension.');
      return;
    }
    setSaving(true);
    setError('');
    try {
      const result = await invoke<Schedule>('save_background_schedule', {
        planningEnabled: planning, enabled: draft.enabled, windows: draft.enabled ? draft.windows : null, lowUsage: draft.lowUsage,
      });
      setDraft(result);
      setSaved(true);
    } catch {
      setError('Impossible d’enregistrer les réglages de performances du profil.');
    } finally {
      setSaving(false);
    }
  }

  return (
    <section className="settings-card grid gap-3" aria-labelledby="performance-title">
      <h2 id="performance-title" className="font-semibold">Performances</h2>
      {draft ? <form onSubmit={save}>
        <fieldset disabled={saving} className="grid justify-items-start gap-3">
          <label><input type="checkbox" checked={planning} onChange={(event) => {
            const planningEnabled = event.target.checked;
            const enabled = draft.enabled || (planningEnabled && !usage.enabled);
            edit({ ...draft, planningEnabled, enabled, windows: enabled && !draft.windows.length ? [firstWindow] : draft.windows });
          }} /> Planifier les calculs lourds</label>
          <fieldset disabled={!planning} className="grid justify-items-start gap-3">
            <legend>Conditions de planification</legend>
            <label><input type="checkbox" checked={draft.enabled} onChange={(event) => {
              const enabled = event.target.checked;
              edit({ ...draft, enabled, windows: enabled && !draft.windows.length ? [firstWindow] : draft.windows });
            }} /> Limiter les calculs aux plages horaires</label>
            {draft.enabled && <>
              <p>Les horaires sont locaux. Une plage peut se terminer le lendemain.</p>
              {draft.windows.map((w, i) => (
                <fieldset key={i} className="flex flex-wrap items-end gap-3">
                  <legend>Plage {i + 1}</legend>
                  <label>Jour <select value={w.day} onChange={(e) => updateWindow(i, { day: e.target.value })}>
                    {Object.entries(scheduleDays).map(([value, name]) => <option key={value} value={value}>{name}</option>)}
                  </select></label>
                  <label>Début <input type="time" required value={w.start} onChange={(e) => updateWindow(i, { start: e.target.value })} /></label>
                  <label>Fin <input type="time" required value={w.end} onChange={(e) => updateWindow(i, { end: e.target.value })} /></label>
                  <ActionButton size="sm" disabled={draft.windows.length === 1}
                    onClick={() => edit({ ...draft, windows: draft.windows.filter((_, n) => n !== i) })}>Retirer la plage {i + 1}</ActionButton>
                </fieldset>
              ))}
              <ActionButton onClick={() => edit({ ...draft, windows: [...draft.windows, firstWindow] })}>Ajouter une plage</ActionButton>
            </>}
            <label><input type="checkbox" checked={usage.enabled} onChange={(event) =>
              edit({ ...draft, lowUsage: { ...usage, enabled: event.target.checked } })
            } /> Attendre une faible utilisation du poste</label>
            {draft.lowUsage && <fieldset className="grid gap-2">
              <legend>Conditions de faible utilisation</legend>
              {usageFields.map(([key, label]) => (
                <label key={key}>{label} <input type="number" required
                  min={key === 'idleSeconds' ? 1 : 0} max={key === 'idleSeconds' ? 4294967295 : 100}
                  value={Number.isFinite(usage[key]) ? usage[key] : ''}
                  onChange={(e) => edit({ ...draft, lowUsage: { ...usage, [key]: e.target.valueAsNumber } })}
                /></label>
              ))}
            </fieldset>}
          </fieldset>
          <ActionButton type="submit" busy={saving}>Enregistrer les réglages</ActionButton>
        </fieldset>
      </form> : !error && <StatusMessage tone="pending">Lecture des réglages…</StatusMessage>}
      {error && <StatusMessage tone="error" role="alert">{error}</StatusMessage>}
      {saved && <StatusMessage tone="success">Réglages enregistrés.</StatusMessage>}
    </section>
  );
}
