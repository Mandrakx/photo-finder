import { invoke, isTauri } from '@tauri-apps/api/core';
import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type MouseEvent } from 'react';
import { viewerImage, viewerPan } from '../viewer-image';
import type { LoadPhotoImage } from '../photo-image-loader';
import type { FaceBounds, FaceDetection, FaceDetections, FacePersonChoice, PersonOption } from '../face-detection';
import type { ObjectDetection, ObjectStatus } from '../object-regions';
import errorCodes from '../../contracts/v1/error-codes.json';
import { analysisErrorDetails } from '../analysis-error';
import { ActionButton } from './ActionButton';
import { PhotoMetadata } from './PhotoMetadata';
import { availabilityLabels, type PhotoSummary } from './VirtualPhotoGrid';

const zoomLevels = [1, 1.5, 2, 3, 4];
const centered = { x: 0, y: 0 };
const confidence = new Intl.NumberFormat('fr', { style: 'percent', maximumFractionDigits: 1 });
type ViewerPanel = 'metadata' | 'objects' | 'faces';
const panelTitles: Record<ViewerPanel, string> = {
  metadata: 'Métadonnées', objects: 'Objets détectés', faces: 'Visages',
};

function regionKey(target: EventTarget | null) {
  return target instanceof Element ? target.closest<HTMLElement>('[data-viewer-region]')?.dataset.viewerRegion : undefined;
}

type FaceState =
  | { status: 'loading' | 'idle' | 'analyzing' }
  | { status: 'error'; diagnostic?: ReturnType<typeof analysisErrorDetails> }
  | ({ status: 'ready' } & FaceDetections);

type ViewerProps = {
  photo: PhotoSummary;
  initialFaceId?: string;
  index: number;
  count: number;
  loadThumbnail?: LoadPhotoImage;
  loadPreview?: LoadPhotoImage;
  objectDetection?: ObjectDetection;
  faceDetection?: FaceDetection;
  importRevision?: number;
  personalKeywords?: readonly string[];
  personalText?: string | null;
  onStep: (offset: number) => void;
  onClose: () => void;
};

export function FacePortrait({ portrait, load, alt = 'Portrait' }: { portrait: NonNullable<PersonOption['portrait']>; load: LoadPhotoImage; alt?: string }) {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => load(portrait.photo_id, setUrl), [load, portrait.photo_id]);
  if (!url) return null;
  const { x, y, width, height } = portrait;
  const crop = `inset(${y * 100}% ${(1 - x - width) * 100}% ${(1 - y - height) * 100}% ${x * 100}%)`;
  return <img alt={alt} className="h-12 w-12 object-contain" src={url} style={{ objectViewBox: crop }} />;
}

export function FacePersonEditor({ personOptions, previousPersonId, proposal, loadPortrait, onAssign, idPrefix = "face-person-option" }: {
  idPrefix?: string;
  personOptions: FaceDetection['personOptions'];
  previousPersonId?: string;
  proposal: FaceDetections['faces'][number]['proposed_person'];
  loadPortrait?: LoadPhotoImage;
  onAssign: (choice: FacePersonChoice, displayName: string) => Promise<void>;
}) {
  const [name, setName] = useState('');
  const [options, setOptions] = useState<PersonOption[] | null>([]);
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    void personOptions().then(
      result => { if (active) setOptions(result); },
      () => { if (active) setOptions(null); },
    );
    return () => { active = false; };
  }, [personOptions]);
  async function assign(choice: FacePersonChoice, displayName: string) {
    if (pending) return;
    setPending(true);
    setFailed(false);
    try {
      await onAssign(choice, displayName);
    } catch {
      setFailed(true);
    } finally {
      setPending(false);
    }
  }
  return (
    <form className="grid gap-2" onSubmit={(event) => {
      event.preventDefault();
      const displayName = name.trim();
      if (!previousPersonId && displayName) void assign({ kind: 'create', display_name: displayName }, displayName);
    }}>
      {proposal && !previousPersonId && <fieldset className="grid gap-1">
        <legend>À vérifier</legend>
        <ActionButton disabled={pending} onClick={() => void assign(
          { kind: 'existing', person_id: proposal.person_id }, proposal.display_name,
        )}>Confirmer {proposal.display_name}</ActionButton>
      </fieldset>}
      {options === null && <p role="alert">Impossible de charger les personnes existantes.</p>}
      {options && options.length > 0 && <fieldset className="grid gap-1">
        <legend>Associer à une personne existante</legend>
        {options.map(person => <ActionButton type="button" key={person.person_id} disabled={pending || person.person_id === previousPersonId}
          id={`${idPrefix}-${person.person_id}`} aria-label={`Associer à ${person.display_name}`}
          onClick={() => void assign(previousPersonId
            ? { kind: 'reassign', previous_person_id: previousPersonId, person_id: person.person_id }
            : { kind: 'existing', person_id: person.person_id }, person.display_name)}>
          {person.portrait && loadPortrait && <FacePortrait portrait={person.portrait} load={loadPortrait} />}
          {person.display_name}
        </ActionButton>)}
      </fieldset>}
      {!previousPersonId && <>
        <label className="grid gap-1">
          Nom de la nouvelle personne
          <input value={name} onChange={(event) => setName(event.target.value)} disabled={pending} />
        </label>
        <ActionButton type="submit" disabled={!name.trim() || pending}>Créer et associer</ActionButton>
      </>}
      {failed && <p role="alert">Impossible d’enregistrer cette association.</p>}
    </form>
  );
}

const contextMenuActions = [
  'Ajouter aux favoris',
  'Ajouter à un album',
  'Identifier une personne',
  'Identifier un objet',
];

function ViewerContextMenu({ x, y, onClose, onEscape }: {
  x: number;
  y: number;
  onClose: () => void;
  onEscape: () => void;
}) {
  const menu = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const element = menu.current;
    if (!element) return;
    const placeMenu = () => {
      const { width, height } = element.getBoundingClientRect();
      const margin = 8;
      element.style.left = `${Math.max(margin, Math.min(x, window.innerWidth - width - margin))}px`;
      element.style.top = `${Math.max(margin, Math.min(y, window.innerHeight - height - margin))}px`;
    };

    placeMenu();
    element.querySelector<HTMLElement>('[role="menuitem"]')?.focus({ preventScroll: true });
    const menuSize = new ResizeObserver(placeMenu);
    menuSize.observe(element);
    window.addEventListener('resize', placeMenu);
    return () => {
      menuSize.disconnect();
      window.removeEventListener('resize', placeMenu);
    };
  }, [x, y]);

  useLayoutEffect(() => {
    const element = menu.current;
    if (!element) return;
    const dialog = element.closest('dialog');
    const fullscreen = document.fullscreenElement;

    const isOutsideMenu = (event: Event) => !event.composedPath().includes(element);

    function cancelMenu(event: Event) {
      event.preventDefault();
      onClose();
    }

    function preventOutsidePointerDown(event: PointerEvent) {
      // The host can deliver a pointer event directly to the photo or toolbar.
      const outside = isOutsideMenu(event);
      if (!outside && event.target !== element) return;
      if (outside) event.stopPropagation();
      event.preventDefault();
    }

    function closeOnOutsideClick(event: Event) {
      if (!isOutsideMenu(event)) return;
      event.stopPropagation();
      cancelMenu(event);
    }

    function handleContextMenu(event: Event) {
      event.preventDefault();
      event.stopPropagation();
      if (isOutsideMenu(event)) onClose();
    }

    function closeOnEscape(event: globalThis.KeyboardEvent) {
      if (event.key !== 'Escape') return;
      event.stopPropagation();
      onEscape();
      cancelMenu(event);
    }

    function closeAfterFullscreenExit(event: Event) {
      if (event.target === fullscreen && document.fullscreenElement !== fullscreen) onClose();
    }

    // Escape belongs to the open menu even if the host moves focus outside it.
    document.addEventListener('keydown', closeOnEscape, true);
    document.addEventListener('pointerdown', preventOutsidePointerDown, true);
    document.addEventListener('click', closeOnOutsideClick, true);
    document.addEventListener('contextmenu', handleContextMenu, true);
    // The host can cancel the dialog or leave fullscreen without a page keydown.
    dialog?.addEventListener('cancel', cancelMenu, true);
    if (fullscreen?.contains(element)) {
      document.addEventListener('fullscreenchange', closeAfterFullscreenExit, true);
    }
    return () => {
      document.removeEventListener('keydown', closeOnEscape, true);
      document.removeEventListener('pointerdown', preventOutsidePointerDown, true);
      document.removeEventListener('click', closeOnOutsideClick, true);
      document.removeEventListener('contextmenu', handleContextMenu, true);
      dialog?.removeEventListener('cancel', cancelMenu, true);
      document.removeEventListener('fullscreenchange', closeAfterFullscreenExit, true);
    };
  }, [onClose, onEscape]);

  function useMenuKey(event: KeyboardEvent<HTMLDivElement>) {
    event.stopPropagation();
    if (event.key === 'Tab') {
      onClose();
      return;
    }
    const items = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="menuitem"]'));
    const index = items.findIndex(item => item === document.activeElement);
    let next: number;
    switch (event.key) {
      case 'ArrowDown': next = (index + 1) % items.length; break;
      case 'ArrowUp': next = (index + items.length - 1) % items.length; break;
      case 'Home': next = 0; break;
      case 'End': next = items.length - 1; break;
      default: return;
    }
    event.preventDefault();
    items[next]?.focus();
  }

  return (
    <div className="viewer-context-layer">
      <div ref={menu} className="viewer-context-menu" role="menu" aria-label="Actions sur la photo" onKeyDown={useMenuKey}>
        {contextMenuActions.map((label, index) => (
          <button key={label} type="button" role="menuitem" aria-disabled="true" tabIndex={-1}>
            {index === 0 && <span aria-hidden="true">☆ </span>}{label}
          </button>
        ))}
      </div>
    </div>
  );
}

function ViewerContents({
  photo, initialFaceId, index, count, loadThumbnail, loadPreview, onStep, onClose, fullscreen, onFullscreen, fullscreenError,
  panel, onTogglePanel, onMenuEscape, personalKeywords, personalText, objectDetection, faceDetection,
}: ViewerProps & {
  panel: ViewerPanel | null;
  onTogglePanel: (panel: ViewerPanel) => void;
  fullscreen: boolean;
  onFullscreen: () => void;
  fullscreenError: boolean;
  onMenuEscape: () => void;
}) {
  const [zoomIndex, setZoomIndex] = useState(0);
  const [offset, setOffset] = useState(centered);
  const [failed, setFailed] = useState<ReadonlySet<string>>(new Set());
  const [previewUrl, setPreviewUrl] = useState<string | null>();
  const [aspectRatio, setAspectRatio] = useState<number>();
  const [imageBox, setImageBox] = useState<{ url: string; width: number; height: number } | null>(null);
  const [objectStatus, setObjectStatus] = useState<ObjectStatus>();
  const [objectRevision, refreshObjects] = useState(0);
  const objects = objectStatus?.analysis;
  const objectPending = objectStatus?.state === 'queued' || objectStatus?.state === 'running' || objectStatus?.state === 'paused';
  const [analyzing, setAnalyzing] = useState(false);
  const [objectError, setObjectError] = useState<ReturnType<typeof analysisErrorDetails>>();
  const [hoveredRegion, setHoveredRegion] = useState<string>();
  const [focusedRegion, setFocusedRegion] = useState<string>();
  const highlightedRegion = hoveredRegion ?? focusedRegion;
  useEffect(() => {
    if (!objectDetection) return;
    let active = true;
    let request = 0;
    let unsubscribe: (() => void) | undefined;
    const refresh = () => {
      const current = ++request;
      void objectDetection.read(photo.id).then(
        result => { if (active && current === request) { setObjectStatus(result); setObjectError(undefined); } },
        error => { if (active && current === request) setObjectError(analysisErrorDetails(error)); },
      );
    };
    void objectDetection.subscribe(refresh).then(stop => {
      if (!active) return stop();
      unsubscribe = stop;
      refresh();
    }, error => { if (active) setObjectError(analysisErrorDetails(error)); });
    return () => { active = false; unsubscribe?.(); };
  }, [objectDetection, photo.id, objectRevision]);

  async function analyzeObjects() {
    if (!objectDetection) return;
    setAnalyzing(true);
    setObjectError(undefined);
    try {
      await objectDetection.analyze(photo.id);
      refreshObjects(value => value + 1);
    } catch (error) {
      setObjectError(analysisErrorDetails(error));
    } finally {
      setAnalyzing(false);
    }
  }
  const [faceState, setFaceState] = useState<FaceState>({ status: 'loading' });
  const [selectedFaceId, selectFace] = useState(initialFaceId);
  const [historicalFaceId, setHistoricalFaceId] = useState(initialFaceId);
  const [drawingFace, setDrawingFace] = useState(false);
  const drawStart = useRef<{ x: number; y: number; pointer: number } | null>(null);
  const [draftBox, setDraftBox] = useState<FaceBounds>();
  const [savingFace, setSavingFace] = useState(false);
  const [hidingFace, setHidingFace] = useState(false);
  const [correctingFaceId, setCorrectingFaceId] = useState<string>();
  useEffect(() => {
    if (!faceDetection) return;
    let active = true;
    void faceDetection.read(photo.id).then(
      (result) => {
        if (active) setFaceState(result ? { status: 'ready', ...result } : { status: 'idle' });
      },
      (error) => { if (active) setFaceState({ status: 'error', diagnostic: analysisErrorDetails(error) }); },
    );
    return () => { active = false; };
  }, [faceDetection, photo.id]);

  async function hideFace(faceId: string, priorFaceId?: string) {
    if (!faceDetection || hidingFace) return;
    setHidingFace(true);
    try {
      await faceDetection.hide(photo.id, faceId, priorFaceId);
      setFaceState(current => current.status === 'ready'
        ? { ...current, faces: current.faces.filter(face => face.face_id !== faceId),
            prior_masks: current.prior_masks.filter(mask => mask.face_id !== priorFaceId) } : current);
      if (priorFaceId) setHistoricalFaceId(undefined);
      selectFace(current => current === faceId ? undefined : current);
    } catch (error) {
      setFaceState({ status: 'error', diagnostic: analysisErrorDetails(error) });
    } finally {
      setHidingFace(false);
    }
  }

  async function analyzeFaces() {
    if (!faceDetection) return;
    setFaceState({ status: 'analyzing' });
    selectFace(undefined);
    try {
      const result = await faceDetection.analyze(photo.id);
      setFaceState({ status: 'ready', ...result });
    } catch (error) {
      setFaceState({ status: 'error', diagnostic: analysisErrorDetails(error) });
    }
  }

  const stage = useRef<HTMLDivElement>(null);
  const image = useRef<HTMLImageElement>(null);
  const [contextMenu, setContextMenu] = useState<{ x: number; y: number; trigger: HTMLElement } | null>(null);
  const lastPointer = useRef<{ id: number; x: number; y: number } | null>(null);
  const zoom = zoomLevels[zoomIndex];
  const readPreview = photo.availability === 'available' && loadPreview;
  useEffect(() => {
    if (readPreview) return readPreview(photo.id, setPreviewUrl);
  }, [readPreview, photo.id]);
  const [cached, setCached] = useState<string | null>();
  const fallback = photo.thumbnailRef && (!readPreview || previewUrl === null || (previewUrl && failed.has(previewUrl)));
  useEffect(() => {
    if (fallback && loadThumbnail) return loadThumbnail(photo.id, setCached);
  }, [fallback, loadThumbnail, photo.id]);
  const source = viewerImage({
    ...photo,
    previewUrl: readPreview ? previewUrl : photo.previewUrl,
    thumbnailUrl: cached ?? photo.thumbnailUrl,
  }, failed);
  const url = source?.url;
  const automaticRegions = panel === 'objects' && source?.kind === 'preview' ? objects?.regions : undefined;
  const faces = faceState.status === 'ready' ? faceState.faces : [];
  const visibleFaces = panel === 'faces' && source?.kind === 'preview' ? faces : [];
  const selectedFace = visibleFaces.findIndex(face => face.face_id === selectedFaceId);
  const drawing = drawingFace && panel === 'faces' && source?.kind === 'preview';
  const priorMasks = faceState.status === 'ready' && panel === 'faces' ? faceState.prior_masks : [];
  const reviewMask = source?.kind === 'preview' && priorMasks.find(mask => mask.face_id === historicalFaceId);
  const priorConfirmations = faceState.status === 'ready' && panel === 'faces' ? faceState.prior_confirmations : [];
  const priorConfirmation = source?.kind === 'preview' && priorConfirmations.find(face => face.face_id === historicalFaceId);
  const historicalRegion = reviewMask || priorConfirmation;
  const showRegions = !!historicalRegion || drawing || !!photo.regions?.length || !!automaticRegions?.length || visibleFaces.length > 0;
  let faceStatus: string;
  switch (faceState.status) {
    case 'loading': faceStatus = 'Lecture de l’analyse des visages…'; break;
    case 'idle': faceStatus = 'Visages non analysés.'; break;
    case 'analyzing': faceStatus = 'Analyse des visages en cours…'; break;
    case 'error': {
      const code = faceState.diagnostic?.code;
      faceStatus = code === 'PREVIEW_UNREADABLE' || code === 'FACE_RUNTIME_MISSING' || code === 'YUNET_WEIGHTS_MISSING'
        ? errorCodes[code].message : 'Analyse des visages indisponible.';
      break;
    }
    case 'ready':
      faceStatus = faces.length === 0 ? 'Aucun visage détecté.'
        : faces.length === 1 ? '1 visage détecté.' : String(faces.length) + ' visages détectés.';
      if (faces.some(face => face.score === undefined)) faceStatus = `${faces.length} cadre${faces.length > 1 ? 's' : ''} de visage.`;
      if (faces.length > 0 && source?.kind !== 'preview') faceStatus += ' Aperçu indisponible pour les cadres.';
      break;
  }
  const transform = `translate(${offset.x}px, ${offset.y}px) scale(${zoom})`;

  useLayoutEffect(() => {
    const element = image.current;
    if (!element || !url || !showRegions) return;
    function measure() {
      if (element && url && element.naturalWidth > 0) {
        setImageBox({ url, width: element.clientWidth, height: element.clientHeight });
      }
    }
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    element.addEventListener('load', measure);
    measure();
    return () => {
      observer.disconnect();
      element.removeEventListener('load', measure);
    };
  }, [url, showRegions]);

  function drawnBounds(event: React.PointerEvent): FaceBounds | undefined {
    const start = drawStart.current;
    const rect = image.current?.getBoundingClientRect();
    if (!start || start.pointer !== event.pointerId || !rect?.width || !rect.height) return;
    const x = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    const y = Math.max(0, Math.min(1, (event.clientY - rect.top) / rect.height));
    return { x: Math.min(x, start.x), y: Math.min(y, start.y), width: Math.abs(x - start.x), height: Math.abs(y - start.y) };
  }

  async function saveDrawnFace(bounds: FaceBounds) {
    if (!faceDetection || faceState.status !== 'ready') return;
    setSavingFace(true);
    try {
      const face_id = await faceDetection.add(photo.id, faceState.file_id, faceState.revision, bounds);
      setFaceState(current => current.status === 'ready' ? {
        ...current, faces: [...current.faces, { ...bounds, face_id, confirmed_person: null }],
      } : current);
      selectFace(face_id);
    } catch (error) {
      setFaceState({ status: 'error', diagnostic: analysisErrorDetails(error) });
    } finally {
      setSavingFace(false);
    }
  }

  function pan(x: number, y: number, scale = zoom) {
    const frame = stage.current;
    const img = image.current;
    if (!frame || !img) return;
    setOffset((previous) => viewerPan(
      { x: previous.x + x, y: previous.y + y }, scale,
      { width: frame.clientWidth, height: frame.clientHeight },
      { width: img.clientWidth, height: img.clientHeight },
    ));
  }

  function changeZoom(delta: number) {
    const next = Math.max(0, Math.min(zoomLevels.length - 1, zoomIndex + delta));
    setZoomIndex(next);
    pan(0, 0, zoomLevels[next]);
  }

  function togglePanel(next: ViewerPanel) {
    setDrawingFace(false);
    setHoveredRegion(undefined);
    setFocusedRegion(undefined);
    onTogglePanel(next);
  }

  function resetZoom() {
    setZoomIndex(0);
    setOffset(centered);
  }

  function closeContextMenu() {
    setContextMenu(null);
    const trigger = contextMenu?.trigger;
    const target = trigger?.isConnected ? trigger : stage.current;
    target?.focus({ preventScroll: true });
  }

  function openContextMenuAtTrigger(trigger: HTMLElement) {
    const frame = stage.current;
    const anchor = trigger === frame ? image.current : trigger;
    if (!frame || !anchor) return false;
    const bounds = anchor.getBoundingClientRect();
    const frameBounds = frame.getBoundingClientRect();
    setContextMenu({
      x: Math.max(0, bounds.left, frameBounds.left),
      y: Math.max(0, bounds.top, frameBounds.top),
      trigger,
    });
    return true;
  }

  function openPhotoContextMenu(event: MouseEvent<HTMLDivElement>) {
    const frame = stage.current;
    const photoImage = image.current;
    if (event.defaultPrevented || !frame || !photoImage) return;

    const face = event.target instanceof Element ? event.target.closest<HTMLButtonElement>('.viewer-face-region') : null;
    const trigger = face ?? frame;
    // Chromium can deliver Menu or Shift+F10 as a contextmenu with no changed button.
    if (event.button === -1) {
      if (!face && event.target !== photoImage && event.target !== frame && event.target !== event.currentTarget) return;
      const focused = document.activeElement;
      if (!(focused instanceof HTMLElement)) return;
      const focusedFace = focused instanceof HTMLButtonElement && frame.contains(focused) &&
        focused.matches('.viewer-face-region');
      if ((focused === frame || focusedFace) && openContextMenuAtTrigger(focused)) event.preventDefault();
      return;
    }

    if (event.target !== photoImage && !face) {
      // Check the visible photo when the host delivers a right click to a container.
      if (event.button !== 2 || !photoImage.naturalWidth ||
        (event.target !== frame && event.target !== event.currentTarget)) return;
      const { clientX, clientY } = event;
      const photoBounds = photoImage.getBoundingClientRect();
      const frameBounds = frame.getBoundingClientRect();
      if (clientX < Math.max(photoBounds.left, frameBounds.left) ||
        clientX >= Math.min(photoBounds.right, frameBounds.right) ||
        clientY < Math.max(photoBounds.top, frameBounds.top) ||
        clientY >= Math.min(photoBounds.bottom, frameBounds.bottom)) return;
    }

    event.preventDefault();
    setContextMenu({ x: event.clientX, y: event.clientY, trigger });
  }

  function guardContextMenuKeys(event: KeyboardEvent) {
    if (!contextMenu || !source) return;
    if (event.target instanceof Element && event.target.closest('.viewer-context-menu')) return;

    // The host may move focus back to the photo or toolbar while the menu is open.
    event.stopPropagation();
    if (event.key === 'Tab') closeContextMenu();
    else event.preventDefault();
  }

  function useShortcut(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.target instanceof HTMLElement && event.target.closest('.viewer-panel')) return;
    switch (event.key) {
      case 'ArrowLeft': event.shiftKey ? pan(64, 0) : onStep(-1); break;
      case 'ArrowRight': event.shiftKey ? pan(-64, 0) : onStep(1); break;
      case 'ArrowUp': pan(0, 64); break;
      case 'ArrowDown': pan(0, -64); break;
      case '+':
      case '=': changeZoom(1); break;
      case '-': changeZoom(-1); break;
      case '0': resetZoom(); break;
      default: return;
    }
    event.preventDefault();
  }

  return (
    <div className="viewer-layout" data-panel={panel !== null}
      onContextMenu={openPhotoContextMenu} onKeyDownCapture={guardContextMenuKeys} onKeyDown={useShortcut}>
      <header className="viewer-toolbar">
        <h2 id="viewer-title" className="min-w-0 break-words text-lg font-semibold">{photo.title}</h2>
        <div className="viewer-toolbar-actions">
          <ActionButton aria-pressed={panel === 'metadata'} aria-controls="viewer-panel"
            onClick={() => togglePanel('metadata')}>
            Métadonnées
          </ActionButton>
          {objectDetection && (
            <ActionButton aria-pressed={panel === 'objects'} aria-controls="viewer-panel"
              onClick={() => togglePanel('objects')}>
              Objets détectés
            </ActionButton>
          )}
          {faceDetection && (
            <ActionButton aria-pressed={panel === 'faces'} aria-controls="viewer-panel"
              onClick={() => togglePanel('faces')}>
              Visages
            </ActionButton>
          )}
          <ActionButton variant="ghost" autoFocus onClick={onClose}>Fermer</ActionButton>
        </div>
      </header>
      <div
        ref={stage}
        className="viewer-stage"
        role="group"
        aria-label="Photo active"
        aria-haspopup={source ? 'menu' : undefined}
        aria-expanded={source ? !!contextMenu : undefined}
        aria-keyshortcuts={source ? 'ContextMenu Shift+F10' : undefined}
        tabIndex={source ? 0 : undefined}
        data-drawing={drawing}
        data-pannable={!drawing && zoom > 1 && source !== null}
        onKeyDown={(event) => {
          if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
          const trigger = event.target instanceof HTMLButtonElement ? event.target : event.currentTarget;
          if (openContextMenuAtTrigger(trigger)) event.preventDefault();
        }}
        onPointerDown={(event) => {
          if (drawing) {
            const rect = image.current?.getBoundingClientRect();
            if (!rect || event.button !== 0 || !event.isPrimary || event.clientX < rect.left || event.clientX >= rect.right ||
              event.clientY < rect.top || event.clientY >= rect.bottom) return;
            drawStart.current = { x: (event.clientX - rect.left) / rect.width, y: (event.clientY - rect.top) / rect.height, pointer: event.pointerId };
            event.currentTarget.setPointerCapture(event.pointerId);
            return;
          }
          if (zoom === 1 || !source || event.button !== 0 || !event.isPrimary) return;
          if (event.target instanceof Element && event.target.closest('.viewer-face-region')) return;
          lastPointer.current = { id: event.pointerId, x: event.clientX, y: event.clientY };
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onPointerMove={(event) => {
          if (drawing) {
            setDraftBox(drawnBounds(event));
            return;
          }
          const previous = lastPointer.current;
          if (!previous || previous.id !== event.pointerId) return;
          pan(event.clientX - previous.x, event.clientY - previous.y);
          lastPointer.current = { id: previous.id, x: event.clientX, y: event.clientY };
        }}
        onPointerUp={event => {
          const box = drawing && drawnBounds(event);
          if (!box || box.width <= 0 || box.height <= 0) return;
          setDrawingFace(false);
          void saveDrawnFace(box);
        }}
        onLostPointerCapture={() => { lastPointer.current = null; drawStart.current = null; setDraftBox(undefined); }}
      >
        {source ? (
          <img
            ref={image}
            key={source.url}
            src={source.url}
            alt={photo.title}
            draggable={false}
            style={{ transform, width: aspectRatio ? `min(100cqw, ${aspectRatio * 100}cqh)` : undefined }}
            onLoad={({ currentTarget }) => setAspectRatio(currentTarget.naturalWidth / currentTarget.naturalHeight)}
            onError={() => {
              setFailed((previous) => new Set([...previous, source.url]));
              resetZoom();
              setAspectRatio(undefined);
            }}
          />
        ) : <p role="status">{readPreview && previewUrl === undefined ? 'Chargement de l’aperçu…' : 'Aperçu indisponible.'}</p>}
        {showRegions && source && imageBox?.url === source.url && (
          <div className="viewer-regions" style={{ width: imageBox.width, height: imageBox.height, transform }}>
            {drawing && draftBox && <span className="viewer-region" style={{
              left: draftBox.x * 100 + '%', top: draftBox.y * 100 + '%',
              width: draftBox.width * 100 + '%', height: draftBox.height * 100 + '%',
            }} />}
            {photo.regions?.map(({ x, y, width, height, note }, index) => (
              <span className="viewer-region" key={index}
                data-highlighted={highlightedRegion === `note-${index}`}
                style={{ left: `${100 * x}%`, top: `${100 * y}%`, width: `${100 * width}%`, height: `${100 * height}%` }}>
                <span className="viewer-region-number" aria-hidden="true">{index + 1}</span>
                <span className="sr-only">{note}</span>
              </span>
            ))}
            {automaticRegions?.map(({ x, y, width, height }, index) => (
              <span className="viewer-region viewer-object-region" key={`object-${index}`} aria-hidden="true"
                data-highlighted={highlightedRegion === `object-${index}`}
                style={{ left: `${100 * x}%`, top: `${100 * y}%`, width: `${100 * width}%`, height: `${100 * height}%` }}>
                <span className="viewer-region-number">O{index + 1}</span>
              </span>
            ))}
            {historicalRegion && <span className="viewer-region" role="img" aria-label={priorConfirmation ? "Ancienne zone confirmée" : "Ancienne zone masquée"}
              style={{ borderStyle: 'dashed', left: historicalRegion.bounds.x * 100 + '%', top: historicalRegion.bounds.y * 100 + '%',
                width: historicalRegion.bounds.width * 100 + '%', height: historicalRegion.bounds.height * 100 + '%' }} />}
            {visibleFaces.map(({ face_id, x, y, width, height }, index) => (
              <button
                type="button" className="viewer-region viewer-face-region" key={face_id}
                aria-label={'Visage ' + (index + 1)}
                aria-pressed={selectedFace === index}
                style={{ left: (100 * x) + '%', top: (100 * y) + '%', width: (100 * width) + '%', height: (100 * height) + '%' }}
                disabled={drawing} onClick={() => selectFace(face_id)}>
                <span className="viewer-region-number" aria-hidden="true">V{index + 1}</span>
              </button>
            ))}
          </div>
        )}
      </div>
      <section id="viewer-panel" className="viewer-panel" hidden={!panel}
        aria-labelledby={panel ? 'viewer-panel-title' : undefined} tabIndex={0}
        onPointerOver={(event) => setHoveredRegion(regionKey(event.target))}
        onPointerLeave={() => setHoveredRegion(undefined)}
        onFocus={(event) => setFocusedRegion(regionKey(event.target))}
        onBlur={(event) => setFocusedRegion(regionKey(event.relatedTarget))}>
        {panel && <h3 id="viewer-panel-title" className="mb-3 font-semibold">{panelTitles[panel]}</h3>}
        {panel === 'metadata' && <PhotoMetadata metadata={photo.metadata} personalKeywords={personalKeywords}
          personalText={personalText} regions={photo.regions} />}
        {panel === 'objects' && (
          <div className="grid gap-3 justify-items-start">
            <ActionButton variant="primary" disabled={analyzing || objectPending || (objects === undefined && !objectError) || photo.availability !== 'available'}
              onClick={() => { void analyzeObjects(); }}>
              Analyser les objets
            </ActionButton>
            <p role="status" className="library-muted text-sm">
              {analyzing ? 'Envoi de la demande…' : objectError || objectStatus?.state === 'failed' ? 'Analyse des objets indisponible.'
                : objectStatus?.state === 'queued' ? 'Analyse des objets en attente.'
                : objectStatus?.state === 'running' ? 'Analyse des objets en cours…'
                : objectStatus?.state === 'paused' ? 'Analyse des objets en pause.'
                : objectStatus?.state === 'waiting_source' ? 'En attente de la source.'
                : objects === undefined ? 'Lecture de l’analyse…' : objects === null ? 'Photo non analysée.'
                : objects.regions.length === 0 ? 'Aucun objet détecté.' : ''}
              {objectError && ` Code ${objectError.code} · diagnostic ${objectError.correlationId}.`}
              {objects?.regions.length && source?.kind !== 'preview' ? ' Aperçu indisponible pour les zones.' : null}
            </p>
            {!!objects?.regions.length && (
              <ol className="viewer-object-list" aria-label="Zones détectées" role="list">
                {objects.regions.map(({ label_fr, score }, index) => (
                  <li key={index} data-viewer-region={`object-${index}`} tabIndex={automaticRegions ? 0 : undefined}>
                    <span className="library-muted">O{index + 1}</span>
                    <strong className="font-semibold">{label_fr}</strong>
                    <span className="tabular-nums">{confidence.format(score)}</span>
                  </li>
                ))}
              </ol>
            )}
            {objects && <p className="library-muted break-all text-xs">Modèle {objects.model_id} · Révision {objects.model_version}</p>}
          </div>
        )}
        {panel === 'faces' && (
          <div className="grid gap-3 justify-items-start">
            {faceState.status === 'ready' && source?.kind === 'preview' &&
              <ActionButton aria-pressed={drawing} disabled={savingFace} onClick={() => setDrawingFace(!drawing)}>
                {drawing ? 'Annuler le tracé' : 'Tracer un visage'}
              </ActionButton>}
            {faceState.status !== 'ready' && (
              <ActionButton
                disabled={faceState.status === 'loading' || faceState.status === 'analyzing' || photo.availability !== 'available'}
                onClick={() => { void analyzeFaces(); }}>
                Analyser les visages
              </ActionButton>
            )}
            <p role="status" className="library-muted">
              <span>{faceStatus}</span>
              {faceState.status === 'error' && faceState.diagnostic
                && ` Code ${faceState.diagnostic.code} · diagnostic ${faceState.diagnostic.correlationId}.`}
            </p>
            {priorConfirmations.length > 0 && source?.kind === 'preview' && (
              <section>
                <h4>Visages confirmés avec un ancien détecteur</h4>
                {priorConfirmations.map(face => (
                  <ActionButton key={face.face_id} aria-pressed={historicalFaceId === face.face_id}
                    onClick={() => setHistoricalFaceId(historicalFaceId === face.face_id ? undefined : face.face_id)}>
                    {face.person.display_name} · {face.model_id} {face.model_version}
                  </ActionButton>
                ))}
              </section>
            )}
            {priorMasks.length > 0 && source?.kind === 'preview' && (
              <section>
                <h4>Masquages du modèle précédent à vérifier</h4>
                {priorMasks.map((mask, index) => (
                  <ActionButton key={mask.face_id} aria-pressed={historicalFaceId === mask.face_id}
                    onClick={() => setHistoricalFaceId(historicalFaceId === mask.face_id ? undefined : mask.face_id)}>
                    Zone masquée {index + 1} · {mask.model_id} {mask.model_version}
                  </ActionButton>
                ))}
              </section>
            )}
            {selectedFace >= 0 && (
              <p id="viewer-face-selection" role="status">
                Visage {selectedFace + 1} sélectionné · {visibleFaces[selectedFace].score === undefined ? 'Cadre manuel' : confidence.format(visibleFaces[selectedFace].score)}
                {visibleFaces[selectedFace].confirmed_person && <> · <span>{visibleFaces[selectedFace].confirmed_person.display_name}</span></>}
              </p>
            )}
            {faceDetection && reviewMask && selectedFace >= 0 && visibleFaces[selectedFace].score !== undefined
              && !visibleFaces[selectedFace].confirmed_person && (
              <ActionButton disabled={hidingFace} onClick={() => void hideFace(visibleFaces[selectedFace].face_id, reviewMask.face_id)}>
                Appliquer l’ancien masquage au visage {selectedFace + 1}
              </ActionButton>
            )}
            {faceDetection && selectedFace >= 0 && !visibleFaces[selectedFace].confirmed_person && (
              <ActionButton disabled={hidingFace} onClick={() => { void hideFace(visibleFaces[selectedFace].face_id); }}>
                Masquer ce faux visage
              </ActionButton>
            )}
            {faceDetection && selectedFace >= 0 && visibleFaces[selectedFace].confirmed_person &&
              <ActionButton aria-pressed={correctingFaceId === selectedFaceId}
                onClick={() => setCorrectingFaceId(correctingFaceId === selectedFaceId ? undefined : selectedFaceId)}>
                Corriger l’association
              </ActionButton>}
            {faceDetection && selectedFace >= 0 && (!visibleFaces[selectedFace].confirmed_person || correctingFaceId === selectedFaceId) && (
              <FacePersonEditor key={visibleFaces[selectedFace].face_id} personOptions={faceDetection.personOptions}
                previousPersonId={visibleFaces[selectedFace].confirmed_person?.person_id}
                proposal={visibleFaces[selectedFace].proposed_person}
                loadPortrait={loadThumbnail} onAssign={async (choice, displayName) => {
                const faceId = visibleFaces[selectedFace].face_id;
                const personId = await faceDetection.assignPerson(photo.id, faceId, choice);
                setCorrectingFaceId(current => current === faceId ? undefined : current);
                setFaceState(current => current.status === 'ready' ? {
                  ...current,
                  faces: current.faces.map(face => face.face_id === faceId
                    ? { ...face, proposed_person: null, confirmed_person: { person_id: personId, display_name: displayName } }
                    : face),
                } : current);
              }} />
            )}
          </div>
        )}
      </section>
      <div className="viewer-controls">
        <div className="viewer-actions" role="group" aria-label="Navigation entre les photos">
          <ActionButton disabled={index === 0} onClick={() => onStep(-1)}>Précédente</ActionButton>
          <ActionButton disabled={index === count - 1} onClick={() => onStep(1)}>Suivante</ActionButton>
          <p className="library-muted whitespace-nowrap tabular-nums" role="status">{index + 1} / {count}</p>
        </div>
        <div className="viewer-actions" role="group" aria-label="Zoom">
          <ActionButton disabled={!source || zoomIndex === 0} aria-label="Réduire le zoom" onClick={() => changeZoom(-1)}>−</ActionButton>
          <ActionButton disabled={!source} className="whitespace-nowrap tabular-nums"
            aria-label={`Zoom ${zoom * 100} %. Réinitialiser à 100 %`} onClick={resetZoom}>
            {zoom * 100} %
          </ActionButton>
          <ActionButton disabled={!source || zoomIndex === zoomLevels.length - 1} aria-label="Agrandir le zoom" onClick={() => changeZoom(1)}>+</ActionButton>
        </div>
        <div className="viewer-actions viewer-display">
          <ActionButton aria-pressed={fullscreen} onClick={onFullscreen}>Plein écran</ActionButton>
          <p className="library-muted text-sm" role="status">
            {source?.kind === 'thumbnail' && 'Aperçu de la miniature. '}
            {photo.availability !== 'available' && `Original indisponible — ${availabilityLabels[photo.availability]}. `}
            {fullscreenError && 'Le plein écran système est indisponible.'}
          </p>
        </div>
        <p id="viewer-help" className="sr-only">
          Les flèches gauche et droite changent de photo. Les touches + et − modifient le zoom, et 0 le réinitialise. Maintenez Maj et utilisez les flèches pour déplacer l’image. Sur la photo, Maj+F10 ouvre les actions. Échap ferme le menu ou la visionneuse.
        </p>
      </div>
      {source && contextMenu && (
        <ViewerContextMenu x={contextMenu.x} y={contextMenu.y} onClose={closeContextMenu} onEscape={onMenuEscape} />
      )}
    </div>
  );
}

// Serialize native updates across viewer mounts and skip superseded navigation.
let pendingPriority = Promise.resolve();
let latestPriority = 0;
function setOpenPhoto(photoId: string | null) {
  if (!isTauri()) return;
  const revision = ++latestPriority;
  pendingPriority = pendingPriority.then(async () => {
    if (revision === latestPriority) await invoke('set_open_photo', { photoId });
  }).catch(() => { console.warn('Priorité de la visionneuse indisponible.'); });
}

export function PhotoViewer(props: ViewerProps) {
  useEffect(() => {
    setOpenPhoto(props.photo.id);
    return () => setOpenPhoto(null);
  }, [props.photo.id]);
  const dialog = useRef<HTMLDialogElement>(null);
  const screen = useRef<HTMLDivElement>(null);
  const menuEscapeHeld = useRef(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [fullscreenError, setFullscreenError] = useState(false);
  const [panel, setPanel] = useState<ViewerPanel | null>(props.initialFaceId ? 'faces' : null);
  const available = (panel === 'objects' && !props.objectDetection) || (panel === 'faces' && !props.faceDetection)
    ? null : panel;

  useLayoutEffect(() => {
    const element = dialog.current;
    if (element && !element.open) element.showModal();
  }, []);

  useEffect(() => {
    const element = screen.current;
    const onFullscreenChange = () => setFullscreen(document.fullscreenElement === element);
    document.addEventListener('fullscreenchange', onFullscreenChange);
    return () => document.removeEventListener('fullscreenchange', onFullscreenChange);
  }, []);

  useEffect(() => {
    function releaseMenuEscape() {
      menuEscapeHeld.current = false;
    }
    function onKeyUp(event: globalThis.KeyboardEvent) {
      if (event.key === 'Escape') releaseMenuEscape();
    }
    window.addEventListener('keyup', onKeyUp, true);
    window.addEventListener('blur', releaseMenuEscape);
    return () => {
      window.removeEventListener('keyup', onKeyUp, true);
      window.removeEventListener('blur', releaseMenuEscape);
    };
  }, []);

  function dismiss() {
    if (document.fullscreenElement === screen.current) void document.exitFullscreen().catch(() => {});
    dialog.current?.close();
    props.onClose();
  }

  async function toggleFullscreen() {
    try {
      if (document.fullscreenElement === screen.current) {
        await document.exitFullscreen();
      } else {
        await screen.current?.requestFullscreen();
      }
      setFullscreenError(false);
    } catch {
      setFullscreenError(true);
    }
  }

  return (
    <dialog
      className="photo-viewer"
      ref={dialog}
      aria-labelledby="viewer-title"
      aria-describedby="viewer-help"
      onCancel={(event) => {
        if (event.defaultPrevented) return;
        event.preventDefault();
        // The host can also cancel the dialog after Escape has closed the menu.
        if (!menuEscapeHeld.current) dismiss();
      }}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          // A held Escape can repeat here after its first keydown closed the menu.
          if (!event.repeat) dismiss();
        }
      }}
    >
      <div className="viewer-screen" ref={screen}>
        <ViewerContents
          key={JSON.stringify([props.photo.id, props.photo.previewUrl, props.photo.thumbnailUrl, props.photo.availability, props.importRevision])}
          {...props}
          onClose={dismiss}
          fullscreen={fullscreen}
          onFullscreen={toggleFullscreen}
          fullscreenError={fullscreenError}
          onMenuEscape={() => { menuEscapeHeld.current = true; }}
          panel={available}
          onTogglePanel={(next) => setPanel((current) => current === next ? null : next)}
        />
      </div>
    </dialog>
  );
}
