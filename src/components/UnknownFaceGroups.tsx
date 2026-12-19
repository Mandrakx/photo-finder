import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import type { FaceDetection, FacePersonChoice, PersonOption } from '../face-detection';
import type { LoadPhotoImage } from '../photo-image-loader';
import { ActionButton } from './ActionButton';
import { FacePersonEditor, FacePortrait } from './PhotoViewer';

export type Member = NonNullable<PersonOption['portrait']> & {
  face_id: string;
  detection_index: number;
  name: string;
};

export function Portraits({ members, load, selected, toggle }: {
  members: Member[]; load?: LoadPhotoImage;
  selected?: string[]; toggle?: (id: string) => void;
}) {
  return (
    <ul className="flex flex-wrap gap-3">
      {members.map((face) => (
        <li key={face.face_id}>
          {toggle && <input type="checkbox" checked={selected?.includes(face.face_id) ?? false}
            aria-label={`Sélectionner ${face.name} · Visage ${face.detection_index + 1}`}
            onChange={() => toggle(face.face_id)} />}
          {load && <FacePortrait portrait={face} load={load} alt={`Portrait de ${face.name} · Visage ${face.detection_index + 1}`} />}
          {face.name} · Visage {face.detection_index + 1}
        </li>
      ))}
    </ul>
  );
}

type GroupActions = {
  personOptions: FaceDetection['personOptions'];
  onAssigned: () => void;
};

function GroupSelection({ members, load, personOptions, onAssigned }: GroupActions & {
  members: Member[]; load?: LoadPhotoImage;
}) {
  const [selected, setSelected] = useState<string[]>([]);
  const [saving, setSaving] = useState(false);

  async function assign(choice: FacePersonChoice) {
    const faces = members.filter(face => selected.includes(face.face_id))
      .map(face => [face.photo_id, face.face_id]);
    setSaving(true);
    try {
      await invoke('assign_unknown_faces', { faces, choice });
      onAssigned();
    } finally {
      setSaving(false);
    }
  }

  return <fieldset disabled={saving} className="grid gap-2">
    <Portraits members={members} load={load} selected={selected}
      toggle={id => setSelected(ids => ids.includes(id) ? ids.filter(item => item !== id) : [...ids, id])} />
    {selected.length > 0 && <>
      <p role="status">{`${selected.length} visage${selected.length > 1 ? 's' : ''} à associer`}</p>
      <FacePersonEditor idPrefix={`group-${members[0].face_id}`} proposal={null} loadPortrait={load} personOptions={personOptions} onAssign={assign} />
      <ActionButton onClick={() => setSelected([])}>Annuler la sélection</ActionButton>
    </>}
  </fieldset>;
}

export function UnknownFaceGroups({ loadThumbnail, importRevision, viewing, personOptions, onAssigned }: GroupActions & {
  loadThumbnail?: LoadPhotoImage;
  importRevision: number;
  viewing: boolean;
}) {
  const [revision, setRevision] = useState(0);
  const [groups, setGroups] = useState<Member[][] | null>();
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    if (viewing) return;
    let active = true;
    setGroups(undefined);
    setFailed(false);
    void invoke<Member[][] | null>('unknown_face_groups').then(
      (value) => { if (active) setGroups(value); },
      () => { if (active) setFailed(true); },
    );
    return () => { active = false; };
  }, [revision, importRevision, viewing]);

  const isolated = groups?.filter((group) => group.length === 1).flat() ?? [];
  return (
    <section aria-labelledby="unknown-faces-title" className="grid gap-3">
      <header className="flex items-center gap-3">
        <h2 id="unknown-faces-title" className="text-lg font-semibold">Visages inconnus</h2>
        <ActionButton onClick={() => setRevision((value) => value + 1)}>Actualiser les groupes</ActionButton>
      </header>
      {failed ? <p role="alert">Les groupes sont indisponibles.</p>
        : groups === undefined ? <p role="status">Chargement des groupes…</p>
        : groups === null ? <p role="status">Regroupement en attente.</p>
        : groups.length === 0 && <p role="status">Aucun visage inconnu.</p>}
      {groups?.filter((group) => group.length > 1).map((group, index) => {
        const photos = new Set(group.map((face) => face.photo_id)).size;
        return (
          <section key={group[0].face_id}>
            <h3>Groupe {index + 1} · {group.length} visages · {photos} photo{photos > 1 && 's'}</h3>
            <GroupSelection members={group} load={loadThumbnail} personOptions={personOptions}
              onAssigned={() => { setRevision(value => value + 1); onAssigned(); }} />
          </section>
        );
      })}
      {isolated.length > 0 && <section>
        <h3>Visages isolés ({isolated.length})</h3>
        <Portraits members={isolated} load={loadThumbnail} />
      </section>}
    </section>
  );
}
