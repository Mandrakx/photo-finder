import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

export const indexFormats = ['JPEG', 'PNG', 'WebP', 'TIFF', 'HEIC', 'RAW'] as const;
export type IndexFormat = typeof indexFormats[number];
type Folder = { id: string; label: string };
type FolderOperation = { command: 'choose_folder' } | { command: 'remove_folder'; id: string };

function folderError(error: unknown) {
  if (typeof error === 'object' && error && 'code' in error && error.code === 'UNSAFE_DESTINATION') {
    return 'Ce dossier doit se trouver sur un volume local compatible, dans un espace distinct des données de Photo Finder.';
  }
  return 'Impossible de modifier la sélection des dossiers.';
}

type Device = 'auto' | 'cpu' | 'cuda';
type Preferences = { formats: IndexFormat[]; cacheMib: number; device: Device };
type Change =
  | { field: 'format'; format: IndexFormat; selected: boolean }
  | { field: 'device'; device: Device }
  | { field: 'cache'; mib: number };

export function SourceSettings({ engineReady }: { engineReady: boolean }) {
  const [preferences, setPreferences] = useState<Preferences>();
  const [saving, setSaving] = useState(false);
  const [cacheInput, setCacheInput] = useState('');
  const selectedFormats = preferences?.formats ?? [];
  const [folders, setFolders] = useState<Folder[]>([]);
  const [operation, setOperation] = useState<FolderOperation | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!engineReady) {
      setLoaded(false);
      return;
    }
    let active = true;
    void Promise.all([invoke<Folder[]>('selected_folders'), invoke<Preferences>('import_preferences')]).then(
      ([result, settings]) => {
        if (active) {
          setFolders(result);
          setPreferences(settings);
          setCacheInput(String(settings.cacheMib));
          setLoaded(true);
          setError(undefined);
        }
      },
      () => {
        if (active) setError('Impossible de lire les réglages de la photothèque.');
      },
    );
    return () => { active = false; };
  }, [engineReady]);

  async function changeFolders(next: FolderOperation) {
    setOperation(next);
    setError(undefined);
    try {
      const args = next.command === 'remove_folder' ? { id: next.id } : undefined;
      setFolders(await invoke<Folder[]>(next.command, args));
    } catch (reason) {
      setError(folderError(reason));
    } finally {
      setOperation(null);
    }
  }

  async function changePreference(change: Change) {
    setSaving(true);
    setError(undefined);
    try {
      const updated = await invoke<Preferences>('change_import_preferences', { change });
      setPreferences(updated);
      if (change.field === 'cache') setCacheInput(String(updated.cacheMib));
    } catch {
      setCacheInput(String(preferences?.cacheMib ?? ''));
      setError('Impossible de modifier ce réglage.');
    } finally {
      setSaving(false);
    }
  }

  const foldersUnavailable = !engineReady || !loaded;
  return (
    <section className="grid max-w-3xl gap-5" aria-labelledby="source-settings-title">
      <div>
        <h2 id="source-settings-title" className="text-xl font-semibold">Sources et formats</h2>
        <p className="library-muted">Les dossiers et les réglages sont conservés après la fermeture de Photo Finder.</p>
      </div>
      <fieldset className="grid gap-3 rounded-md border border-[var(--theme-border)] p-4">
        <legend className="px-2 font-semibold">Dossiers locaux</legend>
        {!loaded ? (
          <p className="library-muted">{engineReady && !error ? 'Lecture des dossiers…' : 'Liste des dossiers indisponible.'}</p>
        ) : folders.length > 0 ? (
          <ul className="grid gap-2">
            {folders.map(({ id, label }) => (
              <li key={id} className="flex flex-wrap items-center justify-between gap-2">
                <span className="min-w-0 break-all">{label}</span>
                <ActionButton
                  aria-label={`Retirer le dossier ${label}`}
                  disabled={foldersUnavailable || (operation !== null && (operation.command !== 'remove_folder' || operation.id !== id))}
                  busy={operation?.command === 'remove_folder' && operation.id === id}
                  onClick={() => void changeFolders({ command: 'remove_folder', id })}
                >Retirer</ActionButton>
              </li>
            ))}
          </ul>
        ) : <p className="library-muted">Aucun dossier sélectionné.</p>}
        <ActionButton
          className="justify-self-start"
          disabled={foldersUnavailable || operation?.command === 'remove_folder'}
          busy={operation?.command === 'choose_folder'}
          onClick={() => void changeFolders({ command: 'choose_folder' })}
        >Ajouter un dossier</ActionButton>
      </fieldset>
      <fieldset className="grid gap-3 rounded-md border border-[var(--theme-border)] p-4">
        <legend className="px-2 font-semibold">Formats à indexer</legend>
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
          {indexFormats.map((format) => (
            <label key={format} className="flex min-h-11 items-center gap-2">
              <input type="checkbox" checked={selectedFormats.includes(format)} disabled={foldersUnavailable || saving} onChange={(event) => void changePreference({ field: 'format', format, selected: event.target.checked })} />
              {format}
            </label>
          ))}
        </div>
      </fieldset>
      <fieldset disabled={foldersUnavailable || saving} className="grid gap-3 rounded-md border border-[var(--theme-border)] p-4">
        <legend className="px-2 font-semibold">Cache et analyse locale</legend>
        <form className="flex flex-wrap items-end gap-3" onSubmit={(event) => {
          event.preventDefault();
          void changePreference({ field: 'cache', mib: Number(cacheInput) });
        }}>
          <label className="grid gap-1">
            Taille maximale du cache (Mio)
            <input className="bg-transparent" type="number" min="1" max="4294967295" step="1" required
              value={cacheInput} onChange={(event) => setCacheInput(event.target.value)} />
          </label>
          <button type="submit" disabled={Number(cacheInput) === preferences?.cacheMib}>Appliquer</button>
        </form>
        <label className="grid gap-1">
          Périphérique d’analyse préféré
          <select value={preferences?.device ?? ''} onChange={(event) =>
            void changePreference({ field: 'device', device: event.target.value as Device })}>
            {!preferences && <option value="">Indisponible</option>}
            <option value="auto">Automatique</option>
            <option value="cpu">Processeur (CPU)</option>
            <option value="cuda">Carte graphique (CUDA)</option>
          </select>
        </label>
      </fieldset>
      <p className="library-muted" role="status">
        {loaded && <>{folders.length} {folders.length > 1 ? 'dossiers' : 'dossier'} · </>}
        {!loaded ? 'Formats indisponibles' : selectedFormats.length ? indexFormats.filter((format) => selectedFormats.includes(format)).join(', ') : 'Aucun format sélectionné'}
      </p>
      {error && <StatusMessage tone="error">{error}</StatusMessage>}
    </section>
  );
}
