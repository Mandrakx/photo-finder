import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { ActionButton } from './ActionButton';
import { ThumbnailSettings } from './ThumbnailSettings';
import { StatusMessage } from './StatusMessage';

export const indexFormats = ['JPEG', 'PNG', 'WebP', 'TIFF', 'HEIC', 'RAW'] as const;
export type IndexFormat = typeof indexFormats[number];
export type Folder = { id: string; label: string };
type FolderOperation = { command: 'choose_folder' } | { command: 'remove_folder'; id: string };
type ImportPreferences = { formats: IndexFormat[] };

function folderError(error: unknown) {
  if (typeof error === 'object' && error && 'code' in error && error.code === 'UNSAFE_DESTINATION') {
    return 'Ce dossier doit se trouver sur un volume local compatible, dans un espace distinct des données de Photo Finder.';
  }
  return 'Impossible de modifier la sélection des dossiers.';
}

export function SourceSettings({
  engineReady, onImport, importing,
}: {
  engineReady: boolean;
  onImport: (folder: Folder) => void;
  importing: ReadonlySet<string>;
}) {
  const [folders, setFolders] = useState<Folder[]>([]);
  const [operation, setOperation] = useState<FolderOperation | null>(null);
  const [heic, setHeic] = useState<boolean>();
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState<string>();
  const [selectedFormats, setSelectedFormats] = useState<IndexFormat[]>();
  const [savingFormats, setSavingFormats] = useState(false);
  const [formatError, setFormatError] = useState<string>();

  useEffect(() => {
    if (!engineReady) return;
    let active = true;
    void invoke<ImportPreferences>('import_preferences').then(
      (settings) => { if (active) setSelectedFormats(settings.formats); },
      () => { if (active) setFormatError('Impossible de lire les préférences de formats.'); },
    );
    void invoke<boolean>('heic_available').then(
      (available) => { if (active) setHeic(available); },
      () => { if (active) setHeic(undefined); },
    );
    void invoke<Folder[]>('selected_folders').then(
      (result) => {
        if (active) {
          setFolders(result);
          setLoaded(true);
          setError(undefined);
        }
      },
      () => {
        if (active) setError('Impossible de lire la sélection des dossiers.');
      },
    );
    return () => { active = false; };
  }, [engineReady]);

  async function toggleFormat(format: IndexFormat) {
    if (!selectedFormats || savingFormats) return;
    setSavingFormats(true);
    setFormatError(undefined);
    try {
      const settings = await invoke<ImportPreferences>('change_import_preferences', {
        change: { field: 'format', format, selected: !selectedFormats.includes(format) },
      });
      setSelectedFormats(settings.formats);
    } catch {
      setFormatError('Impossible d’enregistrer les préférences de formats.');
    } finally {
      setSavingFormats(false);
    }
  }

  async function changeFolders(next: FolderOperation) {
    setOperation(next);
    setError(undefined);
    try {
      const args = next.command === 'remove_folder' ? { id: next.id } : undefined;
      const updated = await invoke<Folder[]>(next.command, args);
      setFolders(updated);
      if (next.command === 'choose_folder') {
        for (const folder of updated) {
          if (!folders.some((known) => known.id === folder.id)) onImport(folder);
        }
      }
    } catch (reason) {
      setError(folderError(reason));
    } finally {
      setOperation(null);
    }
  }

  const foldersUnavailable = !engineReady || !loaded;
  return (
    <section className="grid gap-5" aria-labelledby="source-settings-title">
      <div>
        <h2 id="source-settings-title" className="text-xl font-semibold">Sources et formats</h2>
        <p className="library-muted">Ajouter un dossier lance son import en lecture seule.</p>
      </div>
      <section className="settings-card grid gap-3" aria-labelledby="local-folders-title">
        <h3 id="local-folders-title" className="font-semibold">Dossiers locaux</h3>
        {folders.length > 0 ? (
          <ul className="grid gap-2">
            {folders.map(({ id, label }) => (
              <li key={id} className="settings-folder flex flex-wrap items-center gap-3 rounded-md border p-3">
                <span className="min-w-0 flex-[1_1_12rem] [overflow-wrap:anywhere]">{label}</span>
                <div className="ml-auto flex flex-wrap justify-end gap-2">
                  <ActionButton
                    variant="secondary"
                    aria-label={`Importer le dossier ${label}`}
                    busy={importing.has(id)}
                    disabled={foldersUnavailable || operation !== null}
                    onClick={() => onImport({ id, label })}
                  >{importing.has(id) ? 'Import en cours…' : 'Importer'}</ActionButton>
                  <ActionButton
                    variant="danger"
                    aria-label={`Retirer le dossier ${label}`}
                    disabled={foldersUnavailable || importing.has(id) || (operation !== null && (operation.command !== 'remove_folder' || operation.id !== id))}
                    busy={operation?.command === 'remove_folder' && operation.id === id}
                    onClick={() => void changeFolders({ command: 'remove_folder', id })}
                  >Retirer</ActionButton>
                </div>
              </li>
            ))}
          </ul>
        ) : <p className="library-muted">Aucun dossier sélectionné.</p>}
        <ActionButton
          variant="primary"
          className="justify-self-start"
          disabled={foldersUnavailable || operation?.command === 'remove_folder'}
          busy={operation?.command === 'choose_folder'}
          onClick={() => void changeFolders({ command: 'choose_folder' })}
        >Ajouter un dossier</ActionButton>
      </section>
      <div className="settings-card">
        <fieldset className="min-w-0" disabled={!engineReady || !selectedFormats || savingFormats}>
          <legend className="mb-3 font-semibold">Préférences de formats</legend>
          <div className="grid gap-3">
            <p className="library-muted">L’import local traite tous les formats pris en charge.</p>
            {heic === false && <StatusMessage tone="error">
              Décodeur HEIC indisponible. Les fiches restent consultables. Pour voir les images, vérifiez l’installation de libheif et du codec HEVC, puis redémarrez Photo Finder.
            </StatusMessage>}
            {heic && <p className="library-muted">Décodage HEIC disponible.</p>}
            <div className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,7rem),1fr))] gap-3">
              {indexFormats.map((format) => (
                <label key={format} className="settings-format flex min-h-11 cursor-pointer items-center gap-2 rounded-md border px-3">
                  <input type="checkbox" checked={selectedFormats?.includes(format) ?? false} onChange={() => void toggleFormat(format)} />
                  {format}
                </label>
              ))}
            </div>
          </div>
        </fieldset>
      </div>
      {engineReady && <ThumbnailSettings />}
      <p className="library-muted" role="status">
        {folders.length} {folders.length > 1 ? 'dossiers' : 'dossier'}
        {selectedFormats && <> · {selectedFormats.length} {selectedFormats.length > 1 ? 'formats' : 'format'}</>}
      </p>
      {formatError && <StatusMessage tone="error">{formatError}</StatusMessage>}
      {error && <StatusMessage tone="error">{error}</StatusMessage>}
    </section>
  );
}
