import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import type { PersonOption } from '../face-detection';
import type { LoadPhotoImage } from '../photo-image-loader';
import { ActionButton } from './ActionButton';
import { FacePortrait } from './PhotoViewer';

type Member = NonNullable<PersonOption['portrait']> & {
  face_id: string;
  detection_index: number;
  name: string;
};

function Portraits({ members, load }: { members: Member[]; load?: LoadPhotoImage }) {
  return (
    <ul className="flex flex-wrap gap-3">
      {members.map((face) => (
        <li key={face.face_id}>
          {load && <FacePortrait portrait={face} load={load} alt={`Portrait de ${face.name} · Visage ${face.detection_index + 1}`} />}
          {face.name} · Visage {face.detection_index + 1}
        </li>
      ))}
    </ul>
  );
}

export function UnknownFaceGroups({ loadThumbnail, importRevision, viewing }: {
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
            <Portraits members={group} load={loadThumbnail} />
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
