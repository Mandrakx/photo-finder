import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from 'react';
import { viewerImage, viewerPan } from '../viewer-image';
import type { LoadPhotoImage } from '../photo-image-loader';
import type { ObjectDetection, ObjectRegions } from '../object-regions';
import { ActionButton } from './ActionButton';
import { PhotoMetadata } from './PhotoMetadata';
import { availabilityLabels, type PhotoSummary } from './VirtualPhotoGrid';

const zoomLevels = [1, 1.5, 2, 3, 4];
const centered = { x: 0, y: 0 };
const confidence = new Intl.NumberFormat('fr', { style: 'percent', maximumFractionDigits: 1 });
type ViewerPanel = 'metadata' | 'objects';

function regionKey(target: EventTarget | null) {
  return target instanceof Element ? target.closest<HTMLElement>('[data-viewer-region]')?.dataset.viewerRegion : undefined;
}

type ViewerProps = {
  photo: PhotoSummary;
  index: number;
  count: number;
  loadThumbnail?: LoadPhotoImage;
  loadPreview?: LoadPhotoImage;
  objectDetection?: ObjectDetection;
  importRevision?: number;
  personalKeywords?: readonly string[];
  personalText?: string | null;
  onStep: (offset: number) => void;
  onClose: () => void;
};

function ViewerContents({
  photo, index, count, loadThumbnail, loadPreview, onStep, onClose, fullscreen, onFullscreen, fullscreenError,
  panel, onTogglePanel, personalKeywords, personalText, objectDetection,
}: ViewerProps & {
  panel: ViewerPanel | null;
  onTogglePanel: (panel: ViewerPanel) => void;
  fullscreen: boolean;
  onFullscreen: () => void;
  fullscreenError: boolean;
}) {
  const [zoomIndex, setZoomIndex] = useState(0);
  const [offset, setOffset] = useState(centered);
  const [failed, setFailed] = useState<ReadonlySet<string>>(new Set());
  const [previewUrl, setPreviewUrl] = useState<string | null>();
  const [aspectRatio, setAspectRatio] = useState<number>();
  const [imageBox, setImageBox] = useState<{ url: string; width: number; height: number } | null>(null);
  const [objects, setObjects] = useState<ObjectRegions | null>();
  const [analyzing, setAnalyzing] = useState(false);
  const [objectError, setObjectError] = useState(false);
  const readingObjects = objects === undefined && !analyzing && !objectError;
  const [hoveredRegion, setHoveredRegion] = useState<string>();
  const [focusedRegion, setFocusedRegion] = useState<string>();
  const highlightedRegion = hoveredRegion ?? focusedRegion;
  useEffect(() => {
    if (!objectDetection) return;
    let active = true;
    void objectDetection.read(photo.id).then(
      (result) => { if (active) setObjects(result); },
      () => { if (active) setObjectError(true); },
    );
    return () => { active = false; };
  }, [objectDetection, photo.id]);

  async function analyzeObjects() {
    if (!objectDetection) return;
    setAnalyzing(true);
    setObjectError(false);
    try {
      setObjects(await objectDetection.analyze(photo.id));
    } catch {
      setObjectError(true);
    } finally {
      setAnalyzing(false);
    }
  }
  const stage = useRef<HTMLDivElement>(null);
  const image = useRef<HTMLImageElement>(null);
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
  const showRegions = !!photo.regions?.length || !!automaticRegions?.length;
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

  function resetZoom() {
    setZoomIndex(0);
    setOffset(centered);
  }

  function togglePanel(next: ViewerPanel) {
    setHoveredRegion(undefined);
    setFocusedRegion(undefined);
    onTogglePanel(next);
  }

  function useShortcut(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.target instanceof Element && event.target.closest('.viewer-panel')) return;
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
    <div className="viewer-layout" data-panel={panel !== null} onKeyDown={useShortcut}>
      <header className="viewer-toolbar">
        <h2 id="viewer-title" className="min-w-0 break-words text-lg font-semibold">{photo.title}</h2>
        <div className="viewer-toolbar-actions">
          <ActionButton
            aria-pressed={panel === 'metadata'}
            aria-controls="viewer-panel"
            onClick={() => togglePanel('metadata')}
          >Métadonnées</ActionButton>
          {objectDetection && (
            <ActionButton aria-pressed={panel === 'objects'} aria-controls="viewer-panel"
              onClick={() => togglePanel('objects')}>
              Objets détectés
            </ActionButton>
          )}
          <ActionButton variant="ghost" autoFocus onClick={onClose}>Fermer</ActionButton>
        </div>
      </header>
      <div
        ref={stage}
        className="viewer-stage"
        data-pannable={zoom > 1 && source !== null}
        onPointerDown={(event) => {
          if (zoom === 1 || !source || event.button !== 0 || !event.isPrimary) return;
          lastPointer.current = { id: event.pointerId, x: event.clientX, y: event.clientY };
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onPointerMove={(event) => {
          const previous = lastPointer.current;
          if (!previous || previous.id !== event.pointerId) return;
          pan(event.clientX - previous.x, event.clientY - previous.y);
          lastPointer.current = { id: previous.id, x: event.clientX, y: event.clientY };
        }}
        onLostPointerCapture={() => { lastPointer.current = null; }}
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
          </div>
        )}
      </div>
      <section id="viewer-panel" className="viewer-panel" hidden={!panel}
        aria-labelledby={panel ? 'viewer-panel-title' : undefined} tabIndex={0}
        onPointerOver={(event) => setHoveredRegion(regionKey(event.target))}
        onPointerLeave={() => setHoveredRegion(undefined)}
        onFocus={(event) => setFocusedRegion(regionKey(event.target))}
        onBlur={(event) => setFocusedRegion(regionKey(event.relatedTarget))}
      >
        {panel && <h3 id="viewer-panel-title" className="mb-3 font-semibold">{panel === 'metadata' ? 'Métadonnées' : 'Objets détectés'}</h3>}
        {panel === 'metadata' && <PhotoMetadata metadata={photo.metadata} personalKeywords={personalKeywords}
          personalText={personalText} regions={photo.regions} />}
        {panel === 'objects' && (
          <div className="grid gap-3 justify-items-start">
            <ActionButton variant="primary" busy={analyzing}
              disabled={readingObjects || photo.availability !== 'available'}
              onClick={() => { void analyzeObjects(); }}>
              Analyser les objets
            </ActionButton>
            <p role="status" className="library-muted text-sm">
              {analyzing ? 'Analyse des objets en cours…' : objectError ? 'Analyse des objets indisponible.'
                : readingObjects ? 'Lecture de l’analyse…' : objects === null ? 'Photo non analysée.'
                : objects?.regions.length === 0 ? 'Aucun objet détecté.' : ''}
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
            {objects && <p className="library-muted text-xs">Modèle {objects.model_id} · Révision {objects.model_version}</p>}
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
          Les flèches gauche et droite changent de photo. Les touches + et − modifient le zoom, et 0 le réinitialise. Maintenez Maj et utilisez les flèches pour déplacer l’image. Échap ferme la visionneuse.
        </p>
      </div>
    </div>
  );
}

export function PhotoViewer(props: ViewerProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const screen = useRef<HTMLDivElement>(null);
  const [fullscreen, setFullscreen] = useState(false);
  const [fullscreenError, setFullscreenError] = useState(false);
  const [panel, setPanel] = useState<ViewerPanel | null>(null);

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
      onCancel={(event) => { event.preventDefault(); dismiss(); }}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.preventDefault();
          dismiss();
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
          panel={panel === 'objects' && !props.objectDetection ? null : panel}
          onTogglePanel={(next) => setPanel((current) => current === next ? null : next)}
        />
      </div>
    </dialog>
  );
}
