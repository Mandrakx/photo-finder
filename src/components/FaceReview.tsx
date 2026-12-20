import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import type { FaceDetection, PersonOption } from '../face-detection';
import type { LoadPhotoImage } from '../photo-image-loader';
import { ActionButton } from './ActionButton';
import { UnknownFaceGroups, Portraits, type Member } from './UnknownFaceGroups';
import { FacePortrait, PhotoViewer } from './PhotoViewer';
import type { PhotoSummary } from './VirtualPhotoGrid';

type ReviewItem = {
  face: { photo_id: string; face_id: string; name: string; display_name: string; detection_index: number };
  availability: PhotoSummary['availability'];
};

function RenamePerson({ person, onSaved }: { person: PersonOption; onSaved: () => void }) {
  const [name, setName] = useState(person.display_name);
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);

  return <form className="flex flex-wrap items-center gap-2" onSubmit={async event => {
    event.preventDefault();
    if (busy || !name.trim() || name.trim() === person.display_name) return;
    setBusy(true);
    setFailed(false);
    try {
      await invoke('rename_person', { personId: person.person_id, displayName: name.trim() });
      onSaved();
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  }}>
    <label>Nouveau nom <input value={name} disabled={busy} onChange={event => setName(event.target.value)} /></label>
    <ActionButton type="submit" disabled={busy || !name.trim() || name.trim() === person.display_name}>Renommer</ActionButton>
    {failed && <span role="alert">Le renommage a échoué.</span>}
  </form>;
}

function PersonSplit({ person, load, onSplit }: {
  person: PersonOption; load?: LoadPhotoImage; onSplit: (id: string) => void;
}) {
  const [members, setMembers] = useState<Member[] | null>(null);
  const [selected, setSelected] = useState<string[]>([]);
  const [name, setName] = useState('');
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);

  async function open() {
    setFailed(false);
    setBusy(true);
    try {
      setMembers(await invoke<Member[]>('confirmed_group_portraits', { personId: person.person_id }));
      setSelected([]);
      setName('');
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  }

  async function split() {
    setBusy(true);
    setFailed(false);
    try {
      if (!members) return;
      const faces = members.filter(member => selected.includes(member.face_id))
        .map(member => [member.photo_id, member.face_id]);
      const id = await invoke<string>('split_person', { personId: person.person_id, faces, displayName: name.trim() });
      onSplit(id);
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  }

  return <div>{members === null
    ? <ActionButton busy={busy} onClick={open}>Scinder la fiche</ActionButton>
    : <fieldset disabled={busy} className="grid gap-2">
      <legend>Scinder la fiche de {person.display_name}</legend>
      <Portraits members={members} load={load} selected={selected}
        toggle={id => setSelected(ids => ids.includes(id) ? ids.filter(item => item !== id) : [...ids, id])} />
      <label>Nom de la nouvelle fiche <input value={name} onChange={event => setName(event.target.value)} /></label>
      <p role="status">{`${selected.length} visage${selected.length > 1 ? 's' : ''} vers ${name.trim() || 'la nouvelle fiche'} · ${members.length - selected.length} sur ${person.display_name}`}</p>
      <ActionButton busy={busy} disabled={!name.trim() || !selected.length || selected.length === members.length}
        onClick={split}>Confirmer la scission</ActionButton>
      <ActionButton onClick={() => { setMembers(null); setFailed(false); }}>Annuler la scission</ActionButton>
    </fieldset>}
    {failed && <p role="alert">Impossible de scinder cette fiche.</p>}
  </div>;
}

function PersonMergePreview({ first, second, onMerged }: {
  first: PersonOption; second: PersonOption; onMerged: (id: string) => void;
}) {
  const [keep, setKeep] = useState(first.person_id);
  const [preview, setPreview] = useState<{ photos: number; faces: number } | null>(null);
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);

  if (preview) return <section aria-label="Aperçu de fusion" className="grid gap-2">
    <h3>{first.display_name} et {second.display_name}</h3>
    <p>{`${preview.faces} visage${preview.faces > 1 ? 's' : ''} · ${preview.photos} photo${preview.photos > 1 ? 's distinctes' : ' distincte'}`}</p>
    <fieldset disabled={busy}>
      <legend>Identité à conserver</legend>
      {[first, second].map((person, index) => <label key={person.person_id} className="mr-3">
        <input type="radio" name="merge-keep" checked={keep === person.person_id}
          onChange={() => setKeep(person.person_id)} />
        {`Conserver ${person.display_name}${first.display_name === second.display_name ? ` (fiche ${index + 1})` : ''}`}
      </label>)}
    </fieldset>
    <ActionButton busy={busy} onClick={async () => {
      setBusy(true);
      setFailed(false);
      try {
        await invoke('merge_people', { keep, remove: keep === first.person_id ? second.person_id : first.person_id });
        onMerged(keep);
      } catch {
        setFailed(true);
      } finally {
        setBusy(false);
      }
    }}>Confirmer la fusion</ActionButton>
    <ActionButton disabled={busy} onClick={() => { setFailed(false); setPreview(null); }}>Annuler</ActionButton>
    {failed && <p role="alert">La fusion a échoué.</p>}
  </section>;

  return <div>
    <ActionButton busy={busy} onClick={async () => {
      setBusy(true);
      setFailed(false);
      try {
        setPreview(await invoke<{ photos: number; faces: number }>('person_merge_preview', {
          first: first.person_id, second: second.person_id,
        }));
      } catch {
        setFailed(true);
      } finally {
        setBusy(false);
      }
    }}>Aperçu de fusion</ActionButton>
    {failed && <p role="alert">Impossible de charger l’aperçu de fusion.</p>}
  </div>;
}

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
  const [analysis, setAnalysis] = useState({ pending: false, message: '' });

  async function runAnalysis(command: string, message: string) {
    setAnalysis({ pending: true, message: '' });
    try {
      await invoke(command);
      setAnalysis({ pending: false, message });
      setRevision(value => value + 1);
    } catch {
      setAnalysis({ pending: false, message: 'Traitement des visages indisponible.' });
    }
  }

  const viewing = index !== null;
  useEffect(() => {
    if (viewing) return;
    let active = true;
    setItems(null);
    setFailed(false);
    let request = 0;
    let unsubscribe: (() => void) | undefined;
    let pending: ReturnType<typeof setTimeout> | undefined;
    // Matching publishes every 128 scores; reload at most once per second.
    function scheduleRefresh() {
      pending ??= setTimeout(() => { pending = undefined; if (active) void refresh(); }, 1000);
    }
    async function refresh() {
      const current = ++request;
      try {
        const rows = await invoke<ReviewItem[]>('face_review_items');
        if (active && current === request) {
          setItems(rows);
          setFailed(false);
        }
      } catch {
        if (active && current === request) setFailed(true);
      }
    }
    // Subscribe before reading so a publication during initial loading is observed.
    void listen('face_match_published', scheduleRefresh).then(stop => {
      if (!active) return stop();
      unsubscribe = stop;
      void refresh();
    }, () => { if (active) void refresh(); });
    return () => { active = false; clearTimeout(pending); unsubscribe?.(); };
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
        <div className="flex flex-wrap gap-2">
          <ActionButton disabled={analysis.pending} onClick={() =>
            void runAnalysis('analyze_new_faces', 'Vérification des photos sans analyse terminée.')}>
            Analyser les nouvelles photos
          </ActionButton>
          <ActionButton disabled={analysis.pending} onClick={() =>
            void runAnalysis('rerun_face_matching', 'Demande de rapprochement SFace enregistrée.')}>
            Rapprocher sans redétecter (SFace)
          </ActionButton>
          <ActionButton disabled={analysis.pending} onClick={() =>
            void runAnalysis('rebuild_face_references', 'Demande de reconstruction des références SFace enregistrée.')}>
            Reconstruire les références SFace
          </ActionButton>
        </div>
        {analysis.message && <p role="status">{analysis.message}</p>}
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
        {selectedPeople.length === 1 && <RenamePerson key={JSON.stringify([selectedPeople[0].person_id, selectedPeople[0].display_name])}
          person={selectedPeople[0]} onSaved={() => setRevision(value => value + 1)} />}
        {selectedPeople.length === 1 && <PersonSplit key={selectedPeople[0].person_id}
          person={selectedPeople[0]} load={loadThumbnail} onSplit={id => {
            setSelectedIds([id]);
            setRevision(value => value + 1);
          }} />}
        {selectedPeople.length === 2 && <PersonMergePreview key={JSON.stringify(selectedIds)}
          first={selectedPeople[0]} second={selectedPeople[1]} onMerged={id => {
            setSelectedIds([id]);
            setRevision(value => value + 1);
          }} />}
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
