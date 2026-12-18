import { useState } from 'react';
import type { SearchPage } from '../frontend-contract';
import { ActionButton } from './ActionButton';
import { Icon } from './Icons';
import { StatusMessage } from './StatusMessage';

type Filters = SearchPage['filters'];
type Suggestion = SearchPage['suggestions'][number];

function FilterChip({ label, removeLabel, onRemove }: { label: string; removeLabel: string; onRemove: () => void }) {
  return (
    <li className="search-filter-chip">
      <span>{label}</span>
      <ActionButton variant="danger" size="sm" aria-label={removeLabel} onClick={onRemove}>
        <Icon name="close" />
      </ActionButton>
    </li>
  );
}

export function SearchFilters({ page, labels, onEdit }: {
  page: SearchPage;
  labels: ReadonlyMap<string, string>;
  onEdit: (filters: Filters, suggestion?: Suggestion, selected?: { id: string; label: string }) => void;
}) {
  const { filters, suggestions } = page;
  const placeLabel = filters.place_id ? labels.get(filters.place_id) ?? filters.place_id : null;
  const [start, setStart] = useState(filters.dates?.start ?? '');
  const [end, setEnd] = useState(filters.dates?.end ?? '');
  const [invalidDates, setInvalidDates] = useState(false);

  if (!filters.person_ids.length && !filters.place_id && !filters.dates
    && !filters.objects.length && !suggestions.length) return null;

  return (
    <section aria-label="Filtres de recherche" className="mb-4 grid gap-3">
      {(filters.person_ids.length > 0 || placeLabel || filters.dates || filters.objects.length > 0) && (
        <ul className="search-filter-chips" aria-label="Filtres actifs">
          {filters.person_ids.map((id) => (
            <FilterChip key={id} label={`Personne · ${labels.get(id) ?? id}`} removeLabel={`Retirer la personne ${labels.get(id) ?? id}`}
              onRemove={() => onEdit({ ...filters, person_ids: filters.person_ids.filter((person) => person !== id) })} />
          ))}
          {placeLabel && <FilterChip label={`Lieu · ${placeLabel}`} removeLabel={`Retirer le lieu ${placeLabel}`}
            onRemove={() => onEdit({ ...filters, place_id: null })} />}
          {filters.dates && <FilterChip label={`Dates · ${filters.dates.start} – ${filters.dates.end}`}
            removeLabel="Retirer les dates" onRemove={() => onEdit({ ...filters, dates: null })} />}
          {filters.objects.map((keyword) => (
            <FilterChip key={keyword} label={`Mot-clé exact · ${keyword}`} removeLabel={`Retirer le filtre ${keyword}`}
              onRemove={() => onEdit({ ...filters, objects: filters.objects.filter((item) => item !== keyword) })} />
          ))}
        </ul>
      )}
      {filters.dates && (
        <details className="search-filter-dates">
          <summary>Modifier les dates</summary>
          <form className="mt-2 flex flex-wrap items-end gap-2" onSubmit={(event) => {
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
            {invalidDates && <StatusMessage tone="error">La fin doit être postérieure au début.</StatusMessage>}
          </form>
        </details>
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
          <ActionButton variant="ghost" onClick={() => onEdit(filters, suggestion)}>Ignorer</ActionButton>
        </fieldset>
      ))}
    </section>
  );
}
