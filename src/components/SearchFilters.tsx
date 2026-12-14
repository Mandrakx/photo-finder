import { useState } from 'react';
import type { SearchPage } from '../frontend-contract';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

type Filters = SearchPage['filters'];
type Suggestion = SearchPage['suggestions'][number];

export function SearchFilters({ page, labels, onEdit }: {
  page: SearchPage;
  labels: ReadonlyMap<string, string>;
  onEdit: (filters: Filters, suggestion?: Suggestion, selected?: { id: string; label: string }) => void;
}) {
  const { filters, suggestions } = page;
  const [start, setStart] = useState(filters.dates?.start ?? '');
  const [end, setEnd] = useState(filters.dates?.end ?? '');
  const [objects, setObjects] = useState(filters.objects.join('\n'));
  const [invalidDates, setInvalidDates] = useState(false);

  if (!filters.person_ids.length && !filters.place_id && !filters.dates
    && !filters.objects.length && !suggestions.length) return null;

  return (
    <section aria-label="Filtres de recherche" className="mb-5 grid gap-3">
      {filters.person_ids.map((id) => (
        <div key={id} className="flex flex-wrap items-center gap-2">
          <span>Personne · {labels.get(id) ?? id}</span>
          <ActionButton aria-label={`Retirer la personne ${labels.get(id) ?? id}`}
            onClick={() => onEdit({ ...filters, person_ids: filters.person_ids.filter((person) => person !== id) })}>
            Retirer
          </ActionButton>
        </div>
      ))}
      {filters.place_id && (
        <div className="flex flex-wrap items-center gap-2">
          <span>Lieu · {labels.get(filters.place_id) ?? filters.place_id}</span>
          <ActionButton onClick={() => onEdit({ ...filters, place_id: null })}>Retirer le lieu</ActionButton>
        </div>
      )}
      {filters.dates && (
        <form className="flex flex-wrap items-end gap-2" onSubmit={(event) => {
          event.preventDefault();
          if (start >= end) {
            setInvalidDates(true);
            return;
          }
          onEdit({ ...filters, dates: { start, end } });
        }}>
          <label className="grid gap-1">
            Début inclus
            <input className="library-field" type="date" required value={start}
              onChange={(event) => { setStart(event.target.value); setInvalidDates(false); }} />
          </label>
          <label className="grid gap-1">
            Fin exclue
            <input className="library-field" type="date" required value={end}
              onChange={(event) => { setEnd(event.target.value); setInvalidDates(false); }} />
          </label>
          <ActionButton type="submit">Appliquer les dates</ActionButton>
          <ActionButton onClick={() => onEdit({ ...filters, dates: null })}>Retirer les dates</ActionButton>
          {invalidDates && <StatusMessage tone="error">La fin doit être postérieure au début.</StatusMessage>}
        </form>
      )}
      {filters.objects.length > 0 && (
        <form className="flex flex-wrap items-end gap-2" onSubmit={(event) => {
          event.preventDefault();
          const names = new Set(objects.split(/\r?\n/u).map((value) => value.trim()).filter(Boolean));
          onEdit({ ...filters, objects: [...names] });
        }}>
          <label className="grid gap-1">
            Objets, un par ligne
            <textarea className="library-field" rows={Math.min(4, filters.objects.length + 1)}
              value={objects} onChange={(event) => setObjects(event.target.value)} />
          </label>
          <ActionButton type="submit">Appliquer les objets</ActionButton>
          <ActionButton onClick={() => onEdit({ ...filters, objects: [] })}>Retirer les objets</ActionButton>
        </form>
      )}
      {suggestions.map((suggestion) => (
        <fieldset key={`${suggestion.kind}-${suggestion.label}`} className="flex flex-wrap gap-2">
          <legend className="mb-2">
            {suggestion.kind === 'person' ? 'Préciser la personne' : 'Préciser le lieu'} · {suggestion.label}
          </legend>
          {suggestion.candidates.map((candidate) => (
            <ActionButton key={candidate.id} onClick={() => {
              const next = suggestion.kind === 'person'
                ? { ...filters, person_ids: [...new Set([...filters.person_ids, candidate.id])] }
                : { ...filters, place_id: candidate.id };
              onEdit(next, suggestion, candidate);
            }}>
              {candidate.label}
            </ActionButton>
          ))}
          <ActionButton onClick={() => onEdit(filters, suggestion)}>Ignorer</ActionButton>
        </fieldset>
      ))}
    </section>
  );
}
