import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from 'react';
import { viewerImage, viewerPan } from '../viewer-image';
import type { LoadPhotoImage } from '../photo-image-loader';
import { ActionButton } from './ActionButton';
import { PhotoMetadata } from './PhotoMetadata';
import { availabilityLabels, type PhotoSummary } from './VirtualPhotoGrid';

const zoomLevels = [1, 1.5, 2, 3, 4];
const centered = { x: 0, y: 0 };
type MetadataControls = { metadataOpen: boolean; onToggleMetadata: () => void };

type ViewerProps = {
  photo: PhotoSummary;
  index: number;
  count: number;
  loadThumbnail?: LoadPhotoImage;
  loadPreview?: LoadPhotoImage;
  importRevision?: number;
  personalKeywords?: readonly string[];
  personalText?: string | null;
  onStep: (offset: number) => void;
  onClose: () => void;
};

function ViewerContents({
  photo, index, count, loadThumbnail, loadPreview, onStep, onClose, fullscreen, onFullscreen, fullscreenError,
  metadataOpen, onToggleMetadata, personalKeywords, personalText,
}: ViewerProps & MetadataControls & { fullscreen: boolean; onFullscreen: () => void; fullscreenError: boolean }) {
  const [zoomIndex, setZoomIndex] = useState(0);
  const [offset, setOffset] = useState(centered);
  const [failed, setFailed] = useState<ReadonlySet<string>>(new Set());
  const [previewUrl, setPreviewUrl] = useState<string | null>();
  const [aspectRatio, setAspectRatio] = useState<number>();
  const [imageBox, setImageBox] = useState<{ url: string; width: number; height: number } | null>(null);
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
  const showRegions = !!photo.regions?.length;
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

  function useShortcut(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.target instanceof HTMLElement && event.target.closest('.viewer-metadata')) return;
    switch (event.key) {
      case 'ArrowLeft': event.shiftKey ? pan(64, 0) : onStep(-1); break;
      case 'ArrowRight': event.shiftKey ? pan(-64, 0) : onStep(1); break;
      case 'ArrowUp': pan(0, 64); break;
      case 'ArrowDown': pan(0, -64); break;
      case '+':
      case '=': changeZoom(1); break;
      case '-': changeZoom(-1); break;
      case '0': setZoomIndex(0); setOffset(centered); break;
      default: return;
    }
    event.preventDefault();
  }

  return (
    <div className="viewer-layout" data-metadata={metadataOpen} onKeyDown={useShortcut}>
      <header className="viewer-toolbar">
        <h2 id="viewer-title" className="min-w-0 break-words text-lg font-semibold">{photo.title}</h2>
        <div className="viewer-toolbar-actions">
          <ActionButton
            aria-expanded={metadataOpen}
            aria-controls={metadataOpen ? 'viewer-metadata' : undefined}
            onClick={onToggleMetadata}
          >Métadonnées</ActionButton>
          <ActionButton autoFocus onClick={onClose}>Fermer</ActionButton>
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
              setZoomIndex(0);
              setOffset(centered);
              setAspectRatio(undefined);
            }}
          />
        ) : <p role="status">{readPreview && previewUrl === undefined ? 'Chargement de l’aperçu…' : 'Aperçu indisponible.'}</p>}
        {showRegions && source && imageBox?.url === source.url && (
          <div className="viewer-regions" style={{ width: imageBox.width, height: imageBox.height, transform }}>
            {photo.regions?.map(({ x, y, width, height, note }, index) => (
              <span className="viewer-region" key={index}
                style={{ left: `${100 * x}%`, top: `${100 * y}%`, width: `${100 * width}%`, height: `${100 * height}%` }}>
                <span className="viewer-region-number" aria-hidden="true">{index + 1}</span>
                <span className="sr-only">{note}</span>
              </span>
            ))}
          </div>
        )}
      </div>
      {metadataOpen && <PhotoMetadata metadata={photo.metadata} personalKeywords={personalKeywords}
        personalText={personalText} regions={photo.regions} />}
      <div className="viewer-controls">
        <div className="viewer-actions">
          <ActionButton disabled={index === 0} onClick={() => onStep(-1)}>Précédente</ActionButton>
          <ActionButton disabled={index === count - 1} onClick={() => onStep(1)}>Suivante</ActionButton>
          <ActionButton disabled={!source || zoomIndex === 0} aria-label="Réduire le zoom" onClick={() => changeZoom(-1)}>−</ActionButton>
          <span aria-label="Zoom">{zoom * 100} %</span>
          <ActionButton disabled={!source || zoomIndex === zoomLevels.length - 1} aria-label="Agrandir le zoom" onClick={() => changeZoom(1)}>+</ActionButton>
          <ActionButton aria-pressed={fullscreen} onClick={onFullscreen}>Plein écran</ActionButton>
        </div>
        <p className="library-muted" role="status">
          {source?.kind === 'thumbnail' && 'Aperçu de la miniature. '}
          {photo.availability !== 'available' && `Original indisponible — ${availabilityLabels[photo.availability]}. `}
          {fullscreenError && 'Le plein écran système est indisponible. '}
          {index + 1} / {count}
        </p>
        <p id="viewer-help" className="sr-only">
          Les flèches gauche et droite changent de photo. Les touches + et − modifient le zoom. Maintenez Maj et utilisez les flèches pour déplacer l’image. Échap ferme la visionneuse.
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
  const [metadataOpen, setMetadataOpen] = useState(false);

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
          metadataOpen={metadataOpen}
          onToggleMetadata={() => setMetadataOpen((open) => !open)}
        />
      </div>
    </dialog>
  );
}
