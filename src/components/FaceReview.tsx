import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import type { FaceDetection, PersonOption } from '../face-detection';
import type { LoadPhotoImage } from '../photo-image-loader';
import { ActionButton } from './ActionButton';
import { UnknownFaceGroups } from './UnknownFaceGroups';
import { FacePortrait, PhotoViewer } from './PhotoViewer';
import type { PhotoSummary } from './VirtualPhotoGrid';

type ReviewItem = {
  face: { photo_id: string; face_id: string; name: string; display_name: string; detection_index: number };
  availability: PhotoSummary['availability'];
};

export function FaceReview({ faceDetection, loadPreview, loadThumbnail, importRevision, onFindPeople }: {
  faceDetection: FaceDetection;
  loadPreview?: LoadPhotoImage;
  loadThumbnail?: LoadPhotoImage;
  importRevision: number;
  onFindPeople: (people: PersonOption[]) => void;
}) {
  const [revision, setRevision] = useState(0);
  const [items, setItems] = useState<ReviewItem[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [index, setIndex] = useState<number | null>(null);
  const [people, setPeople] = useState<PersonOption[] | null>();
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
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

  useEffect(() => {
    if (viewing) return;
    let active = true;
    void faceDetection.personOptions().then(
      rows => { if (active) setPeople(rows); },
      () => { if (active) setPeople(null); },
    );
    return () => { active = false; };
  }, [faceDetection, revision, importRevision, viewing]);

  const selectedPeople = people?.filter(person => selectedIds.includes(person.person_id)) ?? [];
  const selected = index !== null && items ? items[index] : null;
  return (
    <div className="grid gap-4">
      <section aria-labelledby="known-people-title" className="grid gap-2">
        <h2 id="known-people-title" className="text-lg font-semibold">Personnes connues</h2>
        {people === undefined ? <p role="status">Chargement des personnes…</p>
          : people === null ? <p role="status">Liste des personnes indisponible.</p>
          : !people.length ? <p>Aucune personne nommée.</p>
          : <ul className="flex flex-wrap gap-3">{people.map(person => (
            <li key={person.person_id}>
              <label>
                <input type="checkbox" id={`known-person-${person.person_id}`}
                  checked={selectedIds.includes(person.person_id)}
                  onChange={event => setSelectedIds(event.target.checked
                    ? [...selectedIds, person.person_id] : selectedIds.filter(id => id !== person.person_id))} />
                {person.portrait && loadThumbnail && <FacePortrait portrait={person.portrait} load={loadThumbnail} alt="" />}
                {person.display_name}
              </label>
            </li>
          ))}</ul>}
        {selectedPeople.length > 0 && <ActionButton onClick={() => onFindPeople(selectedPeople)}>
          {selectedPeople.length === 1 ? 'Voir les photos' : 'Voir les photos communes'}
        </ActionButton>}
      </section>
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
