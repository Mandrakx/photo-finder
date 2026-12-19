import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { ActionButton } from './components/ActionButton';
import { PerformanceSettings } from './components/PerformanceSettings';
import { IndexingDashboard } from './components/IndexingDashboard';
import { LibraryNavigation } from './components/LibraryNavigation';
import { indexFormats, SourceSettings, type IndexFormat, type Folder } from './components/SourceSettings';
import { StatusMessage } from './components/StatusMessage';
import { createDetailLookup, type UpdatePersonalTag, type UpdatePersonalText } from './photo-details';
import { createPhotoImageLoader } from './photo-image-loader';
import type { FaceDetection } from './face-detection';
import type { ObjectDetection } from './object-regions';
import type { SearchTransport } from './library-search';
import { createIndexingMonitor, type IndexingTransport, type IndexingView } from './indexing-monitor';
import { completedImportMessage } from './import-notice';
import './index.css';

type EngineState = 'starting' | 'ready' | 'unavailable';

type HealthResponse = {
  version: 1;
  id: string;
} & ({ result: { status: 'ready' } } | { error: { code: string } });

const messages: Record<EngineState, string> = {
  starting: 'Démarrage du moteur local…',
  ready: 'Le moteur local répond.',
  unavailable: 'Le moteur local est indisponible.',
};

const statusTones = {
  starting: 'pending',
  ready: 'success',
  unavailable: 'error',
} as const;

const searchPhotos: SearchTransport = (request) => invoke('search', { request });
function nativeImageLoader(command: 'photo_thumbnail' | 'photo_preview') {
  return createPhotoImageLoader(async (photoId) => {
    const jpeg = await invoke<ArrayBuffer>(command, { photoId });
    return new Blob([jpeg], { type: 'image/jpeg' });
  });
}
const loadThumbnail = nativeImageLoader('photo_thumbnail');
const loadPreview = nativeImageLoader('photo_preview');
const objectDetection: ObjectDetection = {
  read: (photoId) => invoke('photo_object_state', { photoId }),
  analyze: (photoId) => invoke('analyze_photo_objects', { photoId }),
  subscribe: (refresh) => listen('object_job_changed', refresh),
};
const faceDetection: FaceDetection = {
  read: (photoId) => invoke('photo_face_detections', { photoId }),
  analyze: (photoId) => invoke('analyze_photo_faces', { photoId }),
  personOptions: () => invoke('face_person_options'),
  add: (photoId, fileId, revision, bounds) => invoke('add_manual_face', { photoId, fileId, revision, bounds }),
  hide: (photoId, faceId, priorFaceId) => invoke('hide_unconfirmed_face', { photoId, faceId, priorFaceId }),
  assignPerson: (photoId, faceId, choice) => invoke('assign_face_person', { photoId, faceId, choice }),
};
const indexingTransport: IndexingTransport = {
  unfinished: () => invoke<unknown[]>('unfinished_indexing_jobs'),
  subscribe: (receive) => listen<unknown>('indexing_progress', ({ payload }) => receive(payload)),
  request: (command, request) => invoke(command, { request }),
};

async function checkEngine(): Promise<EngineState> {
  const request = { version: 1, id: 'startup', params: {} };

  try {
    const response = await invoke<HealthResponse>('health_check', { request });
    if (
      response.version === request.version && response.id === request.id &&
      'result' in response && response.result.status === 'ready'
    ) {
      return 'ready';
    }
  } catch {
    // Keep diagnostics from the IPC channel out of the interface.
  }
  return 'unavailable';
}

function App() {
  const [state, setState] = useState<EngineState>('starting');
  const [formats, setFormats] = useState<readonly IndexFormat[]>(indexFormats);
  const busySources = useRef(new Set<string>());
  const [importing, setImporting] = useState<ReadonlySet<string>>(new Set());
  const [importNotice, setImportNotice] = useState<{ failed: boolean; message: string }>();
  const [importRevision, setImportRevision] = useState(0);
  const readDetails = useMemo(() => createDetailLookup((photoId) => invoke('photo_details', { photoId })), [importRevision]);
  const activeLookup = useRef(readDetails);
  useEffect(() => { activeLookup.current = readDetails; }, [readDetails]);
  async function acceptEdit(photoId: string, pending: Promise<unknown>) {
    try {
      return readDetails.accept(photoId, await pending);
    } catch (error) {
      readDetails.invalidate(photoId);
      throw error;
    } finally {
      // An import can replace the cache while the annotation is being saved.
      if (activeLookup.current !== readDetails) activeLookup.current.invalidate(photoId);
    }
  }
  const updatePersonalTag: UpdatePersonalTag = (photoId, expectedRevision, tag, add) =>
    acceptEdit(photoId, invoke('edit_personal_tag', { photoId, expectedRevision, tag, add }));
  const updatePersonalText: UpdatePersonalText = (photoId, expectedRevision, text) =>
    acceptEdit(photoId, invoke('set_personal_text', { photoId, expectedRevision, text }));

  async function importFolder({ id, label }: Folder) {
    if (busySources.current.has(id)) return;
    busySources.current.add(id);
    setImporting(new Set(busySources.current));
    setImportNotice(undefined);
    try {
      const { issues } = await invoke<{ issues: number }>('import_source', { sourceId: id });
      setImportNotice({ failed: false, message: completedImportMessage(label, issues) });
    } catch {
      setImportNotice({ failed: true, message: `Import interrompu pour ${label}. Vous pouvez le relancer dans les paramètres.` });
    } finally {
      busySources.current.delete(id);
      setImporting(new Set(busySources.current));
      setImportRevision((revision) => revision + 1);
    }
  }

  const [indexing, setIndexing] = useState<IndexingView>({
    jobs: [], pending: [], failures: [], connectionFailed: false,
  });
  const monitor = useMemo(() => createIndexingMonitor(indexingTransport, setIndexing), []);

  useEffect(() => {
    void checkEngine().then(setState);
  }, []);

  useEffect(() => {
    function connect() { void monitor.connect(); }
    connect();
    window.addEventListener('online', connect);
    return () => {
      window.removeEventListener('online', connect);
      monitor.disconnect();
    };
  }, [monitor]);

  async function refreshEngine() {
    setState('starting');
    setState(await checkEngine());
  }

  const refreshImportedFolders = useCallback(() => setImportRevision((revision) => revision + 1), []);

  function toggleFormat(format: IndexFormat) {
    setFormats((current) => current.includes(format)
      ? current.filter((entry) => entry !== format)
      : [...current, format]);
  }

  return (
    <LibraryNavigation
      searchPhotos={searchPhotos}
      readDetails={readDetails}
      updatePersonalTag={updatePersonalTag}
      updatePersonalText={updatePersonalText}
      loadThumbnail={loadThumbnail}
      loadPreview={loadPreview}
      objectDetection={objectDetection}
      faceDetection={faceDetection}
      importing={importing.size > 0}
      importRevision={importRevision}
      onFoldersIndexed={refreshImportedFolders}
      importSucceeded={importing.size === 0 && importNotice?.failed === false}
      importStatus={importing.size > 0
        ? <StatusMessage tone="pending">Import en cours · {importing.size} {importing.size > 1 ? 'dossiers' : 'dossier'}</StatusMessage>
        : importNotice && <StatusMessage tone={importNotice.failed ? 'error' : 'success'}>{importNotice.message}</StatusMessage>}
      indexing={<IndexingDashboard view={indexing} onControl={monitor.control} onReconnect={monitor.connect} />}
      settings={(
      <div className="grid max-w-3xl gap-5">
        <SourceSettings importing={importing} onImport={importFolder} engineReady={state === 'ready'} selectedFormats={formats} onToggleFormat={toggleFormat} />
        <PerformanceSettings />
        <section className="settings-card grid justify-items-start gap-3" aria-labelledby="engine-title">
          <h2 id="engine-title" className="font-semibold">Moteur local</h2>
          <StatusMessage id="engine-status" tone={statusTones[state]}>{messages[state]}</StatusMessage>
          <ActionButton
            aria-describedby="engine-status"
            busy={state === 'starting'}
            onClick={refreshEngine}
          >
            {state === 'unavailable' ? 'Réessayer' : 'Vérifier le moteur'}
          </ActionButton>
        </section>
      </div>
    )} />
  );
}

const root = document.getElementById('root');
if (!root) throw new Error('Missing application root.');

createRoot(root).render(<App />);
