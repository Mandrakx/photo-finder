import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react';
import { galleryLayout, galleryWindow, physicalOffset, ROW_STRIDE, TILE_GAP } from '../gallery-layout';
import type { DetailLookup } from '../photo-details';
import type { LoadPhotoImage } from '../photo-image-loader';
import { usePhotoDetails } from '../use-photo-details';
import { Icon } from './Icons';
import type { ReaderMetadata } from './PhotoMetadata';

export const availabilityLabels = {
  available: 'Disponible',
  source_offline: 'Source indisponible',
  missing: 'Fichier manquant',
} as const;

export type PhotoSummary = Readonly<{
  id: string;
  title: string;
  availability: keyof typeof availabilityLabels;
  thumbnailRef?: string;
  thumbnailUrl?: string | null;
  previewUrl?: string | null;
  metadata?: ReaderMetadata;
  regions?: readonly Readonly<{ x: number; y: number; width: number; height: number; note: string }>[];
}>;

type Measurements = { width: number; height: number; top: number };

function Thumbnail({ photo, load, selected }: { photo: PhotoSummary; load?: LoadPhotoImage; selected: boolean }) {
  const [loaded, setLoaded] = useState<string | null>();
  const [unavailable, setUnavailable] = useState(false);
  const canLoad = Boolean(photo.thumbnailRef);
  useEffect(() => {
    if (load && canLoad) return load(photo.id, setLoaded);
  }, [load, photo.id, canLoad]);
  const fromCatalog = load && photo.thumbnailRef;
  const url = fromCatalog ? loaded : photo.thumbnailUrl;
  const pending = fromCatalog && loaded === undefined;
  return (
    <span className="photo-grid-thumbnail">
      {url && !unavailable ? (
        <img alt="" src={url} draggable={false} onError={() => setUnavailable(true)} />
      ) : pending ? (
        <span className="photo-grid-skeleton"><span className="sr-only">Chargement de la miniature</span></span>
      ) : <span className="photo-grid-placeholder">Miniature indisponible</span>}
      {selected && <span className="photo-grid-check"><Icon name="check" /></span>}
      {photo.availability !== 'available' && (
        <span className="photo-grid-availability">{availabilityLabels[photo.availability]}</span>
      )}
    </span>
  );
}

function TileTitle({ photo, lookup }: { photo: PhotoSummary; lookup?: DetailLookup }) {
  const title = usePhotoDetails(lookup, photo.id)?.details?.name || photo.title;
  return <span className="photo-grid-title" title={title}>{title}</span>;
}

function readMeasurements(grid: HTMLDivElement, viewport: HTMLElement): Measurements {
  return {
    width: grid.clientWidth,
    height: viewport.clientHeight,
    top: viewport.getBoundingClientRect().top + viewport.clientTop - grid.getBoundingClientRect().top,
  };
}

export function VirtualPhotoGrid({
  photos,
  selectedIds,
  lookup,
  loadThumbnail,
  importRevision,
  onSelect,
  onOpen,
  focusRequest,
  viewportRef,
}: {
  photos: readonly PhotoSummary[];
  selectedIds: ReadonlySet<string>;
  lookup?: DetailLookup;
  loadThumbnail?: LoadPhotoImage;
  importRevision?: number;
  onSelect: (id: string, additive: boolean) => void;
  onOpen: (index: number) => void;
  focusRequest: { index: number } | null;
  viewportRef: RefObject<HTMLElement | null>;
}) {
  const gridRef = useRef<HTMLDivElement>(null);
  const pendingFocus = useRef<number | null>(null);
  const processedFocus = useRef(focusRequest);
  const [focusedIndex, setFocusedIndex] = useState<number | null>(null);
  const previousMetrics = useRef<Measurements | null>(null);
  const [metrics, setMetrics] = useState<Measurements>({ width: 0, height: 0, top: 0 });
  const layout = galleryLayout(photos.length, metrics.width);
  const visible = galleryWindow(layout, metrics.top, metrics.height);
  const focusedRow = focusedIndex === null || focusedIndex >= photos.length
    ? null : Math.floor(focusedIndex / layout.columns);
  const rows = Array.from({ length: visible.pastLastRow - visible.firstRow }, (_, offset) => visible.firstRow + offset);
  // Keep the focused button available if the user scrolls by pointer without changing focus.
  if (focusedRow !== null && (focusedRow < visible.firstRow || focusedRow >= visible.pastLastRow)) {
    rows.push(focusedRow);
    rows.sort((a, b) => a - b);
  }
  const tabStop = focusedRow !== null ? focusedIndex : visible.firstVisible * layout.columns;

  useEffect(() => {
    const grid = gridRef.current;
    const viewport = viewportRef.current;
    if (!grid || !viewport) return;

    let frame = 0;
    const measure = () => {
      frame = 0;
      let next = readMeasurements(grid, viewport);
      const previous = previousMetrics.current;
      const newLayout = galleryLayout(photos.length, next.width);
      if (previous && galleryLayout(photos.length, previous.width).columns !== newLayout.columns) {
        const oldLayout = galleryLayout(photos.length, previous.width);
        const oldWindow = galleryWindow(oldLayout, previous.top, previous.height);
        const topIndex = oldWindow.firstVisible * oldLayout.columns;
        const focusedButton = document.activeElement?.closest<HTMLElement>('[data-photo-index]');
        const activeIndex = focusedButton && grid.contains(focusedButton)
          ? Number(focusedButton.dataset.photoIndex) : null;
        if (activeIndex !== null) pendingFocus.current = activeIndex;

        if (previous.top >= 0 || activeIndex !== null) {
          let desired = Math.floor(topIndex / newLayout.columns) * ROW_STRIDE;
          if (activeIndex !== null) {
            const activeRowTop = Math.floor(activeIndex / newLayout.columns) * ROW_STRIDE;
            desired = Math.max(activeRowTop + ROW_STRIDE - next.height, Math.min(desired, activeRowTop));
          }
          viewport.scrollTop = viewport.scrollTop - next.top + physicalOffset(newLayout, desired, next.height);
          next = readMeasurements(grid, viewport);
        }
      }

      previousMetrics.current = next;
      if (!previous || previous.width !== next.width || previous.height !== next.height || previous.top !== next.top) {
        setMetrics(next);
      }
    };

    function scheduleMeasure() {
      if (!frame) frame = requestAnimationFrame(measure);
    }

    measure();
    const observer = new ResizeObserver(scheduleMeasure);
    observer.observe(grid);
    observer.observe(viewport);
    // Filters and banners can move the grid without resizing the track itself.
    if (grid.parentElement) observer.observe(grid.parentElement);
    viewport.addEventListener('scroll', scheduleMeasure, { passive: true });
    return () => {
      observer.disconnect();
      viewport.removeEventListener('scroll', scheduleMeasure);
      cancelAnimationFrame(frame);
    };
  }, [photos.length, viewportRef]);

  useLayoutEffect(() => {
    if (pendingFocus.current === null) return;
    const button = gridRef.current?.querySelector<HTMLButtonElement>(`[data-photo-index="${pendingFocus.current}"]`);
    if (button) {
      pendingFocus.current = null;
      button.focus({ preventScroll: true });
    }
  });

  function focusPhoto(next: number) {
    const viewport = viewportRef.current;
    const grid = gridRef.current;
    if (!grid || !viewport) return;

    const targetTop = Math.floor(next / layout.columns) * ROW_STRIDE;
    const currentTop = visible.logical + Math.min(metrics.top, 0);
    let desiredTop: number | null = null;
    if (targetTop < currentTop) {
      desiredTop = targetTop;
    } else if (targetTop + ROW_STRIDE > currentTop + metrics.height) {
      desiredTop = targetTop + ROW_STRIDE - metrics.height;
    }
    if (desiredTop !== null) {
      const topOfGrid = viewport.scrollTop - readMeasurements(grid, viewport).top;
      viewport.scrollTop = topOfGrid + physicalOffset(layout, desiredTop, metrics.height);
      const nextMetrics = readMeasurements(grid, viewport);
      previousMetrics.current = nextMetrics;
      setMetrics(nextMetrics);
    }
    const mounted = grid.querySelector<HTMLButtonElement>(`[data-photo-index="${next}"]`);
    if (mounted) {
      pendingFocus.current = null;
      mounted.focus({ preventScroll: true });
    } else {
      pendingFocus.current = next;
    }
    setFocusedIndex(next);
  }

  useLayoutEffect(() => {
    if (focusRequest && focusRequest !== processedFocus.current) {
      processedFocus.current = focusRequest;
      focusPhoto(focusRequest.index);
    }
  });

  function moveFocus(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    if (!event.ctrlKey && !event.metaKey && !event.altKey && event.key.toLowerCase() === 'o') {
      event.preventDefault();
      onOpen(index);
      return;
    }
    if ((event.ctrlKey || event.metaKey) && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      onSelect(photos[index].id, true);
      return;
    }

    let next;
    switch (event.key) {
      case 'ArrowLeft': next = index - 1; break;
      case 'ArrowRight': next = index + 1; break;
      case 'ArrowUp': next = index - layout.columns; break;
      case 'ArrowDown': next = index + layout.columns; break;
      case 'Home': next = event.ctrlKey ? 0 : index - index % layout.columns; break;
      case 'End': next = event.ctrlKey ? photos.length - 1 : index - index % layout.columns + layout.columns - 1; break;
      default: return;
    }
    event.preventDefault();
    next = Math.max(0, Math.min(next, photos.length - 1));
    if (next !== index) focusPhoto(next);
  }

  return (
    <>
      <p className="sr-only" id="photo-grid-help">Utilisez les flèches pour naviguer, Entrée pour sélectionner et O pour ouvrir la visionneuse. Appuyez sur Ctrl et Entrée pour ajouter ou retirer une photo.</p>
      <div
        ref={gridRef}
        role="grid"
        aria-label="Photos"
        aria-describedby="photo-grid-help"
        aria-rowcount={layout.rows}
        aria-colcount={layout.columns}
        aria-multiselectable="true"
        className="photo-grid"
        style={{ height: layout.trackHeight }}
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) setFocusedIndex(null);
        }}
      >
        {rows.map((row) => {
          const firstIndex = row * layout.columns;
          const items = photos.slice(firstIndex, firstIndex + layout.columns);
          return (
            <div
              key={row}
              role="row"
              aria-rowindex={row + 1}
              className="photo-grid-row"
              style={{
                top: row * ROW_STRIDE + visible.positionShift,
                gridTemplateColumns: `repeat(${layout.columns}, minmax(0, 1fr))`,
                height: ROW_STRIDE - TILE_GAP,
                gap: TILE_GAP,
              }}
            >
              {items.map((photo, column) => {
                const index = firstIndex + column;
                const selected = selectedIds.has(photo.id);
                return (
                  <div key={photo.id} role="gridcell" aria-colindex={column + 1} aria-selected={selected}>
                    <button
                      type="button"
                      className="photo-grid-tile"
                      data-photo-index={index}
                      aria-pressed={selected}
                      aria-keyshortcuts="O"
                      tabIndex={index === tabStop ? 0 : -1}
                      onFocus={() => setFocusedIndex(index)}
                      onKeyDown={(event) => moveFocus(event, index)}
                      onClick={(event) => onSelect(photo.id, event.ctrlKey || event.metaKey)}
                      onDoubleClick={(event) => {
                        if (!event.ctrlKey && !event.metaKey) onOpen(index);
                      }}
                    >
                      <Thumbnail
                        key={JSON.stringify([photo.thumbnailRef, photo.thumbnailUrl, photo.availability, importRevision])}
                        photo={photo}
                        load={loadThumbnail}
                        selected={selected}
                      />
                      <TileTitle photo={photo} lookup={lookup} />
                    </button>
                  </div>
                );
              })}
            </div>
          );
        })}
      </div>
    </>
  );
}
