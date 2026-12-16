export const ROW_STRIDE = 192;
export const TILE_GAP = 12;

const MIN_TILE_WIDTH = 144;
const MAX_TRACK_HEIGHT = 24_000_000;
const OVERSCAN_ROWS = 2;

export function galleryLayout(count: number, width: number) {
  const columns = Math.max(1, Math.floor((width + TILE_GAP) / (MIN_TILE_WIDTH + TILE_GAP)));
  const rows = Math.ceil(count / columns);
  const height = rows * ROW_STRIDE;
  return { columns, rows, height, trackHeight: Math.min(height, MAX_TRACK_HEIGHT) };
}

type GalleryLayout = ReturnType<typeof galleryLayout>;

function scrollExtent(height: number, viewportHeight: number) {
  return Math.max(0, height - viewportHeight);
}

function clamp(value: number, end: number) {
  return Math.max(0, Math.min(value, end));
}

export function physicalOffset(layout: GalleryLayout, logicalOffset: number, viewportHeight: number) {
  const maximum = scrollExtent(layout.height, viewportHeight);
  if (maximum === 0) return 0;
  return clamp(logicalOffset, maximum) * scrollExtent(layout.trackHeight, viewportHeight) / maximum;
}

export function galleryWindow(layout: GalleryLayout, relativeTop: number, viewportHeight: number) {
  const physicalExtent = scrollExtent(layout.trackHeight, viewportHeight);
  const physical = clamp(relativeTop, physicalExtent);
  const logical = physicalExtent > 0 ? physical * scrollExtent(layout.height, viewportHeight) / physicalExtent : 0;
  const firstVisible = Math.floor(logical / ROW_STRIDE);
  const visibleHeight = Math.max(0, viewportHeight + Math.min(relativeTop, 0));
  const pastVisible = Math.ceil((logical + visibleHeight) / ROW_STRIDE);
  return {
    firstVisible,
    firstRow: Math.max(0, firstVisible - OVERSCAN_ROWS),
    pastLastRow: Math.min(layout.rows, pastVisible + OVERSCAN_ROWS),
    logical,
    positionShift: physical - logical,
    visibleHeight,
  };
}
