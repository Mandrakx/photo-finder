
import { invoke } from '@tauri-apps/api/core';
import { useCallback, useEffect, useRef, useState, type RefObject } from 'react';
import { folderCheck, setFolderCheck, type FolderRule } from '../folder-selection';
import type { LoadPhotoImage } from '../photo-image-loader';
import type { DetailLookup } from '../photo-details';
import { ActionButton } from './ActionButton';
import { Icon } from './Icons';
import { PhotoViewer } from './PhotoViewer';
import { StatusMessage } from './StatusMessage';
import { VirtualPhotoGrid, type PhotoSummary } from './VirtualPhotoGrid';

type Coverage = { files: number; matched: number; incomplete: boolean };

type Root = { id: string; label: string; indexed: number };
type Overview = {
  roots: Root[];
  files: number;
  folders: number;
  original_bytes: number;
  catalog_bytes: number | null;
};
type Folder = { name: string; indexed: number };
type Location = { root: Root; path: string[] };
type Contents = {
  folders: Folder[];
  indexed: number;
  accessible: boolean;
  photos: { id: string; name: string; availability: PhotoSummary['availability'] }[];
  next_cursor: string | null;
};
type Report = {
  created: number; modified: number; moved: number; unchanged: number;
  issues: number; interrupted: boolean; discovered: number; examined: number;
  indexed_folders: number; indexing: boolean;
};
type Progress = {
  status: 'running' | 'done' | 'error';
  source: string | null;
  sources_total: number;
  sources_finished: number;
  sources_failed: number;
  last_error: { code: string; message: string; correlation_id: string } | null;
  elapsed_ms: number;
  report: Report;
};

const metadataUnavailable = 'METADATA_WORKER_UNAVAILABLE';
const unit = new Intl.NumberFormat('fr', { maximumFractionDigits: 1 });
const zeroReport: Report = {
  created: 0, modified: 0, moved: 0, unchanged: 0, issues: 0, interrupted: false,
  discovered: 0, examined: 0, indexed_folders: 0, indexing: false,
};

function formatBytes(bytes: number | null) {
  if (bytes === null) return 'Indisponible';
  const units = ['o', 'Kio', 'Mio', 'Gio', 'Tio'];
  let n = 0;
  while (bytes >= 1024 && n < units.length - 1) { bytes /= 1024; n++; }
  return unit.format(bytes) + ' ' + units[n];
}

function ProgressPanel({ progress }: { progress: Progress }) {
  const { report } = progress;
  const indexed = report.created + report.modified + report.moved;
  const checked = indexed + report.unchanged;
  const running = progress.status === 'running';
  const workerUnavailable = progress.last_error?.code === metadataUnavailable;
  const speed = progress.elapsed_ms >= 1000 ? report.examined * 1000 / progress.elapsed_ms : 0;
  const phase = running
    ? progress.source === null ? 'Démarrage de l’indexation…' : report.indexing ? 'Indexation en cours…' : 'Inventaire des dossiers…'
    : workerUnavailable ? progress.last_error?.message
    : progress.status === 'error' ? (checked > 0 ? 'Indexation partielle.' : 'Échec de l’indexation.')
    : 'Indexation terminée.';
  return (
    <section className="folder-progress" aria-label="Suivi de l’indexation">
      <StatusMessage tone={running ? 'pending' : progress.status === 'error' ? 'error' : 'ready'}>{phase}</StatusMessage>
      {progress.source && <p className="folder-current-source">{progress.source}</p>}
      {running && <progress aria-label="Fichiers examinés" {...(report.indexing && report.discovered > 0
        ? { value: report.examined, max: report.discovered } : {})} />}
      <dl className="folder-metrics">
        <div><dt>Racines traitées</dt><dd>{progress.sources_finished} / {progress.sources_total}</dd></div>
        <div><dt>Dossiers avec photos vérifiées</dt><dd>{unit.format(report.indexed_folders)}</dd></div>
        <div><dt>Fichiers examinés / découverts</dt><dd>{unit.format(report.examined)} / {unit.format(report.discovered)}</dd></div>
        <div><dt>Fichiers ajoutés ou mis à jour</dt><dd>{unit.format(indexed)}</dd></div>
        <div><dt>Fichiers déjà à jour</dt><dd>{unit.format(report.unchanged)}</dd></div>
        <div><dt>Débit moyen depuis le départ</dt><dd>{unit.format(speed) + ' fichiers/s'}</dd></div>
      </dl>
      {!running && checked > 0 && <p>{unit.format(checked) + (checked === 1 ? ' photo vérifiée' : ' photos vérifiées')}</p>}
      {!running && checked === 0 && progress.status === 'done' && <p>Aucune photo compatible n’a été indexée dans la sélection.</p>}
      {report.issues > 0 && <p>{report.issues} problème{report.issues === 1 ? '' : 's'} pendant le parcours.</p>}
      {progress.sources_failed > 0 && <p>{progress.sources_failed} source{progress.sources_failed === 1 ? '' : 's'} en échec.
        {progress.last_error && <> {progress.last_error.message}</>}
      </p>}
      {report.interrupted && <p>Le dernier passage a été interrompu.</p>}
    </section>
  );
}
type NodeState = { location: Location; opened: boolean; data?: Contents; pending?: boolean; failed?: boolean };

function key({ root, path }: Location) {
  return JSON.stringify([root.id, ...path]);
}

function FolderCheckbox({ name, state, onChange, disabled }: {
  name: string; state: ReturnType<typeof folderCheck>; onChange: () => void; disabled: boolean;
}) {
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (input.current) input.current.indeterminate = state === 'mixed';
  }, [state]);
  return <input ref={input} type="checkbox" className="folder-check" aria-label={'Indexer ' + name}
    aria-checked={state === 'mixed' ? 'mixed' : state} checked={state === true} onChange={onChange} disabled={disabled} />;
}

function CatalogCheckbox({ name, indexed, coverage, failed }: {
  name: string; indexed: number; coverage?: Coverage; failed: boolean;
}) {
  const full = !!coverage && coverage.files > 0 && coverage.matched === coverage.files && !coverage.incomplete;
  const mixed = !full && (indexed > 0 || failed || coverage?.incomplete === true);
  const title = failed || coverage?.incomplete ? 'Couverture non vérifiable'
    : !coverage && indexed > 0 ? 'Vérification de la couverture…'
    : full ? 'Branche entièrement indexée'
    : mixed ? 'Branche partiellement indexée' : 'Aucune photo indexée';
  return <input type="checkbox" className="folder-check" checked={full} disabled
    ref={(element) => { if (element) element.indeterminate = mixed; }}
    aria-checked={mixed ? 'mixed' : full}
    aria-label={'Présence dans le catalogue · ' + name} title={title} />;
}

export function FolderTree({ viewportRef, readDetails, loadThumbnail, loadPreview, importRevision, onIndexed }: {
  viewportRef: RefObject<HTMLElement | null>;
  readDetails?: DetailLookup;
  loadThumbnail?: LoadPhotoImage;
  loadPreview?: LoadPhotoImage;
  importRevision: number;
  onIndexed: () => void;
}) {
  const [overview, setOverview] = useState<Overview>();
  const roots = overview?.roots ?? [];
  const [coverage, setCoverage] = useState<Record<string, Record<string, Coverage> | null>>({});
  const [rules, setRules] = useState<Record<string, FolderRule[]>>({});
  const [nodes, setNodes] = useState<Record<string, NodeState>>({});
  const [active, setActive] = useState<Location>();
  const [selected, setSelected] = useState<string>();
  const [viewer, setViewer] = useState<number>();
  const [focusRequest, setFocusRequest] = useState<{ index: number } | null>(null);
  const [loadingRoots, setLoadingRoots] = useState(true);
  const [choosing, setChoosing] = useState(false);
  const [loadingPage, setLoadingPage] = useState(false);
  const [progress, setProgress] = useState<Progress>();
  const [submitting, setSubmitting] = useState(false);
  const indexing = submitting || progress?.status === 'running';
  const lastProgress = useRef<Progress | undefined>(undefined);
  const [status, setStatus] = useState<{ text: string; error: boolean }>();
  const [rootError, setRootError] = useState(false);
  const request = useRef(new Map<string, symbol>());
  const loadedNodes = useRef(new Map<string, Location>());

  const refreshRoots = useCallback(async () => {
    try {
      setOverview(await invoke<Overview>('folder_roots'));
      setRootError(false);
    } catch { setRootError(true); }
    finally { setLoadingRoots(false); }
  }, []);

  const load = useCallback(async (location: Location, opened?: boolean, after?: string) => {
    const id = key(location);
    const token = Symbol();
    request.current.set(id, token);
    loadedNodes.current.set(id, location);
    setNodes((old) => ({
      ...old, [id]: { location, data: old[id]?.data, opened: opened ?? old[id]?.opened ?? false, pending: true },
    }));
    try {
      const result = await invoke<Contents>('read_folder', { id: location.root.id, path: location.path, after });
      if (request.current.get(id) !== token) return;
      setNodes((old) => ({ ...old, [id]: {
        location, opened: old[id]?.opened ?? false,
        data: after ? { ...result, photos: [...(old[id]?.data?.photos ?? []), ...result.photos] } : result,
      } }));
    } catch {
      if (request.current.get(id) !== token) return;
      setNodes((old) => ({ ...old, [id]: { ...old[id], pending: false, failed: true } }));
    }
  }, []);

  useEffect(() => {
    void refreshRoots();
    for (const location of loadedNodes.current.values()) void load(location);
  }, [refreshRoots, load, importRevision]);

  useEffect(() => {
    let current = true;
    setCoverage({});
    async function check() {
      for (const root of overview?.roots ?? []) {
        if (!current) break;
        if (root.indexed === 0) continue;
        let result: Record<string, Coverage> | null = null;
        try { result = await invoke<Record<string, Coverage>>('folder_coverage', { id: root.id }); }
        catch { /* The checkbox distinguishes unavailable coverage from completion. */ }
        if (current) setCoverage((old) => ({ ...old, [root.id]: result }));
      }
    }
    void check();
    return () => { current = false; };
  }, [overview]);

  async function addFolder() {
    setChoosing(true);
    try {
      await invoke('choose_folder');
      await refreshRoots();
    } catch { setStatus({ text: 'Impossible d’ajouter ce dossier.', error: true }); }
    finally { setChoosing(false); }
  }

  useEffect(() => {
    let mounted = true;
    const poll = async () => {
      try {
        const current = await invoke<Progress | null>('folder_index_progress');
        if (!mounted || !current || (submitting && current.status !== 'running')) return;
        const previous = lastProgress.current;
        lastProgress.current = current;
        setProgress(current);
        if (!submitting && previous?.status === 'running' && current.status !== 'running' &&
            current.last_error?.code !== metadataUnavailable) onIndexed();
      } catch {
        if (mounted && !submitting && lastProgress.current?.status === 'running') {
          setStatus({ text: 'Le suivi de la progression est momentanément indisponible.', error: true });
        }
      }
    };
    void poll();
    const timer = window.setInterval(() => { void poll(); }, 600);
    return () => { mounted = false; window.clearInterval(timer); };
  }, [submitting, onIndexed]);

  async function indexSelection() {
    const selections = roots.filter((root) => rules[root.id]?.some((rule) => rule.included))
      .map((root) => ({ id: root.id, rules: rules[root.id] }));
    if (!selections.length || indexing) return;
    setSubmitting(true);
    setStatus(undefined);
    setProgress({
      status: 'running', source: null, sources_total: selections.length, sources_finished: 0,
      sources_failed: 0, last_error: null, elapsed_ms: 0, report: zeroReport,
    });
    try {
      const result = await invoke<Progress>('index_folders', { selections });
      lastProgress.current = result;
      setProgress(result);
      if (result.last_error?.code !== metadataUnavailable) onIndexed();
    } catch (reason) {
      setProgress(undefined);
      const code = typeof reason === 'object' && reason && 'code' in reason ? String(reason.code) : undefined;
      setStatus({ text: 'Impossible de lancer ou de terminer l’indexation.' + (code ? ' Code ' + code + '.' : ''), error: true });
      onIndexed();
    } finally { setSubmitting(false); }
  }

  function folderRow(location: Location, name: string, count?: number) {
    const id = key(location);
    const node = nodes[id];
    const state = folderCheck(location.path, rules[location.root.id] ?? []);
    const indexed = node?.data?.indexed ?? count;
    const unavailable = node?.failed || node?.data?.accessible === false;
    const running = indexing && progress?.source === location.root.label && location.path.length === 0;
    const pending = running || (node?.pending && indexed === undefined);
    const current = active !== undefined && id === key(active);
    const countLabel = indexed === undefined ? 'Statut à charger'
      : indexed === 0 ? 'Aucune photo indexée'
      : indexed.toLocaleString('fr') + (indexed === 1 ? ' photo indexée' : ' photos indexées');
    const caption = running ? 'Indexation en cours…' : unavailable ? 'Indisponible · ' + countLabel
      : pending ? 'Lecture…' : countLabel;
    return (
      <li key={id}>
        <div className="folder-row" data-current={current}>
          <button type="button" className="folder-reveal" aria-label={(node?.opened ? 'Replier ' : 'Développer ') + name}
            aria-expanded={node?.opened ?? false} onClick={() => {
              if (node?.opened) setNodes((old) => ({ ...old, [id]: { ...old[id], opened: false } }));
              else if (node?.data) setNodes((old) => ({ ...old, [id]: { ...old[id], opened: true } }));
              else void load(location, true);
            }}><Icon name={node?.opened ? 'chevronDown' : 'chevronRight'} /></button>
          <FolderCheckbox name={name} state={state} disabled={Boolean(indexing)} onChange={() => {
            setRules((old) => ({ ...old, [location.root.id]: setFolderCheck(location.path, old[location.root.id] ?? [], state !== true) }));
          }} />
          <CatalogCheckbox name={name} indexed={indexed ?? 0}
            coverage={coverage[location.root.id]?.[location.path.join('/').toUpperCase()]}
            failed={coverage[location.root.id] === null} />
          <button type="button" className="folder-name" aria-current={current ? 'true' : undefined} onClick={() => {
            setActive(location);
            setSelected(undefined);
            setViewer(undefined);
            setFocusRequest(null);
            if (!node?.data || node.failed) void load(location, true);
            else setNodes((old) => ({ ...old, [id]: { ...old[id], opened: true } }));
          }}><Icon name="dossiers" /> <span>{name}</span></button>
          <span className="folder-state" data-tone={pending ? 'pending' : unavailable ? 'error' : indexed ? 'ready' : 'empty'}>
            {caption}
          </span>
        </div>
        {node?.opened && node.data && node.data.folders.length > 0 && (
          <ul className="folder-children">
            {node.data.folders.map((child) => folderRow({ root: location.root, path: [...location.path, child.name] }, child.name, child.indexed))}
          </ul>
        )}
      </li>
    );
  }

  const activeNode = active && nodes[key(active)];
  const data = activeNode?.data;
  const photos: PhotoSummary[] = data?.photos.map((photo) => ({
    id: photo.id, title: photo.name, thumbnailRef: photo.id, availability: photo.availability,
  })) ?? [];
  const viewed = viewer === undefined ? undefined : photos[viewer];
  const hasSelection = roots.some((root) => rules[root.id]?.some((rule) => rule.included));

  return (
    <div className="folder-workspace">
      <section aria-label="Arborescence des dossiers" className="folder-tree">
        <div className="folder-actions">
          <ActionButton variant="secondary" busy={choosing} disabled={Boolean(indexing)} onClick={() => void addFolder()}>Ajouter une racine</ActionButton>
          <ActionButton variant="primary" disabled={!hasSelection} busy={Boolean(indexing)} onClick={() => void indexSelection()}>
            Indexer la sélection
          </ActionButton>
        </div>
        <p className="library-muted">La première case sélectionne la branche à indexer. Une barre indique une sélection partielle. La seconde case indique la couverture du catalogue. Une coche signifie que la branche est complète. Une barre indique une couverture partielle ou en cours de vérification.</p>
        {overview && <dl className="folder-metrics" aria-label="Taille de la photothèque et de l’index">
          <div><dt>Dossiers indexés</dt><dd>{unit.format(overview.folders)}</dd></div>
          <div><dt>Fichiers indexés</dt><dd>{unit.format(overview.files)}</dd></div>
          <div><dt>Taille cumulée des fichiers indexés</dt><dd>{formatBytes(overview.original_bytes)}</dd></div>
          <div><dt>Taille de l’index SQLite</dt><dd>{formatBytes(overview.catalog_bytes)}</dd></div>
        </dl>}
        {progress && <ProgressPanel progress={progress} />}
        {status && <StatusMessage tone={status.error ? 'error' : 'success'}>{status.text}</StatusMessage>}
        {rootError && <StatusMessage tone="error">La liste des dossiers est indisponible.</StatusMessage>}
        {loadingRoots ? <StatusMessage tone="pending">Chargement des dossiers…</StatusMessage>
          : !roots.length && !rootError ? <p className="library-muted">Aucune racine. Ajoutez un dossier pour parcourir ses sous-dossiers.</p>
          : <ul className="folder-roots">{roots.map((root) => folderRow({ root, path: [] }, root.label, root.indexed))}</ul>}
      </section>
      {active && <section aria-labelledby="folder-photos-title" className="folder-photos">
        <h2 id="folder-photos-title" className="font-semibold">
          {[active.root.label, ...active.path].map((part, index) => (
            <span key={index}>{index > 0 && <span className="library-muted"> / </span>}{part}</span>
          ))}
        </h2>
        {(activeNode?.failed || data?.accessible === false) && <StatusMessage tone="error">Dossier indisponible.</StatusMessage>}
        {activeNode?.pending && !data && <StatusMessage tone="pending">Chargement des photos…</StatusMessage>}
        {data?.accessible && photos.length === 0 && <p className="library-muted">{data.indexed ? 'Les photos indexées de cette branche sont dans ses sous-dossiers.' : 'Aucune photo indexée directement dans ce dossier.'}</p>}
        {!!photos.length && <VirtualPhotoGrid key={key(active)} photos={photos} selectedIds={new Set(selected ? [selected] : [])}
          lookup={readDetails} loadThumbnail={loadThumbnail} importRevision={importRevision}
          onSelect={setSelected} onOpen={setViewer} viewportRef={viewportRef} focusRequest={focusRequest} />}
        {data?.next_cursor && <ActionButton busy={loadingPage || activeNode?.pending} onClick={() => {
          setLoadingPage(true);
          void load(active, undefined, data.next_cursor ?? undefined).finally(() => setLoadingPage(false));
        }}>Afficher la suite du dossier</ActionButton>}
        {viewed && viewer !== undefined && <PhotoViewer photo={viewed} index={viewer} count={photos.length}
          loadThumbnail={loadThumbnail} loadPreview={loadPreview}
          onStep={(step) => setViewer(viewer + step)} onClose={() => {
            setViewer(undefined);
            setFocusRequest({ index: viewer });
          }} />}
      </section>}
    </div>
  );
}
