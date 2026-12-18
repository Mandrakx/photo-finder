
import { invoke } from '@tauri-apps/api/core';
import { useCallback, useEffect, useRef, useState, type RefObject } from 'react';
import { folderCheck, setFolderCheck, type FolderRule } from '../folder-selection';
import type { LoadPhotoImage } from '../photo-image-loader';
import type { DetailLookup } from '../photo-details';
import { ActionButton } from './ActionButton';
import { PhotoViewer } from './PhotoViewer';
import { StatusMessage } from './StatusMessage';
import { VirtualPhotoGrid, type PhotoSummary } from './VirtualPhotoGrid';

type Root = { id: string; label: string; indexed: number };
type Folder = { name: string; indexed: number };
type Location = { root: Root; path: string[] };
type Contents = {
  folders: Folder[];
  indexed: number;
  accessible: boolean;
  photos: { id: string; name: string; availability: PhotoSummary['availability'] }[];
  next_cursor: string | null;
};
type Report = { created: number; modified: number; moved: number; unchanged: number; issues: number; interrupted: boolean };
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

export function FolderTree({ viewportRef, readDetails, loadThumbnail, loadPreview, importRevision, onIndexed }: {
  viewportRef: RefObject<HTMLElement | null>;
  readDetails?: DetailLookup;
  loadThumbnail?: LoadPhotoImage;
  loadPreview?: LoadPhotoImage;
  importRevision: number;
  onIndexed: () => void;
}) {
  const [roots, setRoots] = useState<Root[]>([]);
  const [rules, setRules] = useState<Record<string, FolderRule[]>>({});
  const [nodes, setNodes] = useState<Record<string, NodeState>>({});
  const [active, setActive] = useState<Location>();
  const [selected, setSelected] = useState<string>();
  const [viewer, setViewer] = useState<number>();
  const [loadingRoots, setLoadingRoots] = useState(true);
  const [choosing, setChoosing] = useState(false);
  const [loadingPage, setLoadingPage] = useState(false);
  const [indexing, setIndexing] = useState<string>();
  const [status, setStatus] = useState<{ text: string; error: boolean }>();
  const [rootError, setRootError] = useState(false);
  const request = useRef(new Map<string, symbol>());
  const loadedNodes = useRef(new Map<string, Location>());

  const refreshRoots = useCallback(async () => {
    try {
      setRoots(await invoke<Root[]>('folder_roots'));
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

  async function addFolder() {
    setChoosing(true);
    try {
      await invoke('choose_folder');
      await refreshRoots();
    } catch { setStatus({ text: 'Impossible d’ajouter ce dossier.', error: true }); }
    finally { setChoosing(false); }
  }

  async function indexSelection() {
    const picked = roots.filter((root) => rules[root.id]?.some((rule) => rule.included));
    if (!picked.length) return;
    let processed = 0;
    let issues = 0;
    let failed = 0;
    let interrupted = false;
    setStatus(undefined);
    try {
      for (const root of picked) {
        setIndexing(root.id);
        try {
          const report = await invoke<Report>('index_folders', { id: root.id, rules: rules[root.id] });
          processed += report.created + report.modified + report.moved + report.unchanged;
          issues += report.issues;
          interrupted ||= report.interrupted;
        } catch { failed++; }
      }
      const text = [
        processed ? processed.toLocaleString('fr') + (processed === 1 ? ' photo vérifiée' : ' photos vérifiées') : 'Aucune photo indexée lors de ce passage',
        issues ? issues + (issues === 1 ? ' problème de lecture' : ' problèmes de lecture') : '',
        failed ? failed + (failed === 1 ? ' source en échec' : ' sources en échec') : '',
        interrupted ? 'Passage interrompu' : '',
      ].filter(Boolean).join(' · ');
      setStatus({ text, error: issues > 0 || failed > 0 || interrupted });
    } finally { setIndexing(undefined); onIndexed(); }
  }

  function folderRow(location: Location, name: string, count?: number) {
    const id = key(location);
    const node = nodes[id];
    const state = folderCheck(location.path, rules[location.root.id] ?? []);
    const indexed = node?.data?.indexed ?? count;
    const caption = node?.pending ? 'Lecture…'
      : node?.failed || node?.data?.accessible === false ? 'Indisponible'
      : indexed === undefined ? 'Statut à charger'
      : indexed === 0 ? 'Aucune photo indexée'
      : indexed.toLocaleString('fr') + (indexed === 1 ? ' photo indexée' : ' photos indexées');
    return (
      <li key={id}>
        <div className="folder-row" data-current={active && id === key(active)}>
          <button type="button" className="folder-reveal" aria-label={(node?.opened ? 'Replier ' : 'Développer ') + name}
            aria-expanded={node?.opened ?? false} onClick={() => {
              if (node?.opened) setNodes((old) => ({ ...old, [id]: { ...old[id], opened: false } }));
              else if (node?.data) setNodes((old) => ({ ...old, [id]: { ...old[id], opened: true } }));
              else void load(location, true);
            }}>{node?.opened ? '▾' : '▸'}</button>
          <FolderCheckbox name={name} state={state} disabled={Boolean(indexing)} onChange={() => {
            setRules((old) => ({ ...old, [location.root.id]: setFolderCheck(location.path, old[location.root.id] ?? [], state !== true) }));
          }} />
          <button type="button" className="folder-name" onClick={() => {
            setActive(location);
            setSelected(undefined);
            setViewer(undefined);
            if (!node?.data || node.failed) void load(location);
          }}>{name}</button>
          <span className="folder-state">{indexing === location.root.id && !location.path.length ? 'Indexation en cours…' : caption}</span>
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
      <section aria-label="Arborescence des dossiers">
        <div className="folder-actions">
          <ActionButton busy={choosing} disabled={Boolean(indexing)} onClick={() => void addFolder()}>Ajouter une racine</ActionButton>
          <ActionButton disabled={!hasSelection} busy={Boolean(indexing)} onClick={() => void indexSelection()}>
            Indexer la sélection
          </ActionButton>
        </div>
        <p className="library-muted">Une coche inclut le dossier et ses sous-dossiers. Une barre indique une sélection partielle.</p>
        {status && <StatusMessage tone={status.error ? 'error' : 'ready'}>{status.text}</StatusMessage>}
        {rootError && <StatusMessage tone="error">La liste des dossiers est indisponible.</StatusMessage>}
        {loadingRoots ? <p role="status">Chargement des dossiers…</p>
          : !roots.length && !rootError ? <p>Aucune racine. Ajoutez un dossier pour parcourir ses sous-dossiers.</p>
          : <ul className="folder-roots">{roots.map((root) => folderRow({ root, path: [] }, root.label, root.indexed))}</ul>}
      </section>
      {active && <section aria-label="Photos du dossier" className="folder-photos">
        <h2 className="font-semibold">{active.path.at(-1) ?? active.root.label}</h2>
        {(activeNode?.failed || data?.accessible === false) && <p role="status">Dossier indisponible.</p>}
        {activeNode?.pending && !data && <p role="status">Chargement des photos…</p>}
        {data && photos.length === 0 && <p>Aucune photo indexée directement dans ce dossier.</p>}
        {!!photos.length && <VirtualPhotoGrid photos={photos} selectedIds={new Set(selected ? [selected] : [])}
          lookup={readDetails} loadThumbnail={loadThumbnail} importRevision={importRevision}
          onSelect={setSelected} onOpen={setViewer} viewportRef={viewportRef} focusRequest={null} />}
        {data?.next_cursor && <ActionButton busy={loadingPage || activeNode?.pending} onClick={() => {
          setLoadingPage(true);
          void load(active, undefined, data.next_cursor ?? undefined).finally(() => setLoadingPage(false));
        }}>Afficher la suite du dossier</ActionButton>}
        {viewed && viewer !== undefined && <PhotoViewer photo={viewed} index={viewer} count={photos.length}
          loadThumbnail={loadThumbnail} loadPreview={loadPreview}
          onStep={(step) => setViewer(viewer + step)} onClose={() => setViewer(undefined)} />}
      </section>}
    </div>
  );
}
