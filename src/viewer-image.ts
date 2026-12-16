import type { PhotoSummary } from './components/VirtualPhotoGrid';

export function viewerImage(photo: PhotoSummary, failed: ReadonlySet<string>) {
  if (photo.availability === 'available' && photo.previewUrl && !failed.has(photo.previewUrl)) {
    return { kind: 'preview', url: photo.previewUrl } as const;
  }
  if (photo.thumbnailUrl && !failed.has(photo.thumbnailUrl)) {
    return { kind: 'thumbnail', url: photo.thumbnailUrl } as const;
  }
  return null;
}

export function viewerPan(
  offset: { x: number; y: number },
  zoom: number,
  frame: { width: number; height: number },
  image: { width: number; height: number },
) {
  const maxX = Math.max(0, (image.width * zoom - frame.width) / 2);
  const maxY = Math.max(0, (image.height * zoom - frame.height) / 2);
  return {
    x: maxX === 0 ? 0 : Math.max(-maxX, Math.min(offset.x, maxX)),
    y: maxY === 0 ? 0 : Math.max(-maxY, Math.min(offset.y, maxY)),
  };
}
