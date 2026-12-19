import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import type { FaceDetection } from '../face-detection';
import type { LoadPhotoImage } from '../photo-image-loader';
import { ActionButton } from './ActionButton';
import { UnknownFaceGroups } from './UnknownFaceGroups';
import { PhotoViewer } from './PhotoViewer';
import type { PhotoSummary } from './VirtualPhotoGrid';

type ReviewItem = {
  face: { photo_id: string; face_id: string; name: string; display_name: string; detection_index: number };
  availability: PhotoSummary['availability'];
};

export function FaceReview({ faceDetection, loadPreview, loadThumbnail, importRevision }: {
  faceDetection: FaceDetection;
  loadPreview?: LoadPhotoImage;
  loadThumbnail?: LoadPhotoImage;
  importRevision: number;
}) {
  const [revision, setRevision] = useState(0);
  const [items, setItems] = useState<ReviewItem[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [index, setIndex] = useState<number | null>(null);
  const viewing = index !== null;
  useEffect(() => {
    if (viewing) return;
    let active = true;
    setItems(null);
    setFailed(false);
    void invoke<ReviewItem[]>('face_review_items').then(
      (rows) => { if (active) setItems(rows); },
      () => { if (active) setFailed(true); },
    );
    return () => { active = false; };
  }, [revision, importRevision, viewing]);

  const selected = index !== null && items ? items[index] : null;
  return (
    <div className="grid gap-4">
      <section aria-labelledby="face-review-title" className="grid gap-3">
        <header className="flex items-center gap-3">
          <h2 id="face-review-title" className="text-lg font-semibold">À vérifier</h2>
          <ActionButton onClick={() => setRevision((value) => value + 1)}>Actualiser les propositions</ActionButton>
        </header>
        {failed ? <p role="alert">Les propositions sont indisponibles.</p>
          : !items ? <p role="status">Recherche des visages…</p>
          : items.length === 0 && <p role="status">Aucune proposition à vérifier.</p>}
        {items && items.length > 0 && (
          <ul className="grid gap-2">
            {items.map(({ face }, position) => (
              <li key={face.face_id}>
                <ActionButton onClick={() => setIndex(position)}>
                  {face.display_name} · {face.name} · Visage {face.detection_index + 1}
                </ActionButton>
              </li>
            ))}
          </ul>
        )}
        {selected && items && index !== null && (
          <PhotoViewer key={selected.face.face_id}
            photo={{ id: selected.face.photo_id, title: selected.face.name,
              availability: selected.availability, thumbnailRef: selected.face.photo_id }}
            initialFaceId={selected.face.face_id} loadPreview={loadPreview}
            loadThumbnail={loadThumbnail} faceDetection={faceDetection}
            index={index} count={items.length} onClose={() => setIndex(null)}
            onStep={(step) => setIndex(Math.max(0, Math.min(items.length - 1, index + step)))} />
        )}
      </section>
      <UnknownFaceGroups personOptions={faceDetection.personOptions} onAssigned={() => setRevision((value) => value + 1)} loadThumbnail={loadThumbnail} importRevision={importRevision} viewing={viewing} />
    </div>
  );
}
