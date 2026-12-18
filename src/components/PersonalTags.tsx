import { useRef, useState } from 'react';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

export function PersonalTags({ tags, onChange, onFilter }: {
  tags: readonly string[];
  onChange: (tag: string, add: boolean) => Promise<void>;
  onFilter: (tag: string) => void;
}) {
  const [draft, setDraft] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(false);
  const input = useRef<HTMLInputElement>(null);

  async function change(tag: string, add: boolean) {
    if (busy || !tag) return;
    setBusy(true);
    setError(false);
    try {
      await onChange(tag, add);
      if (add) {
        if (input.current?.form?.contains(document.activeElement)) input.current.focus();
        setDraft('');
      }
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="library-detail-section" aria-labelledby="personal-tags-heading">
      <h3 id="personal-tags-heading" className="font-semibold">Tags personnels</h3>
      {tags.length ? (
        <ul className="flex flex-wrap items-start gap-2" role="list">
          {tags.map((tag) => (
            <li key={tag} className="detail-chip-pair">
              <ActionButton size="sm" className="detail-chip detail-chip-label" aria-label={`Filtrer par le tag personnel exact ${tag}`}
                onClick={() => onFilter(tag)}>{tag}</ActionButton>
              <ActionButton variant="danger" size="sm" className="detail-chip detail-chip-remove" busy={busy}
                aria-label={`Retirer le tag personnel ${tag}`} onClick={(event) => {
                  if (event.currentTarget === document.activeElement) input.current?.focus();
                  void change(tag, false);
                }}>×</ActionButton>
            </li>
          ))}
        </ul>
      ) : <p className="library-muted">Aucun</p>}
      <form className="grid gap-2" onSubmit={(event) => {
        event.preventDefault();
        void change(draft.trim(), true);
      }}>
        <label htmlFor="personal-tag-input">Nouveau tag personnel</label>
        <div className="personal-tag-fields">
          <input ref={input} id="personal-tag-input" className="library-field w-full" value={draft} readOnly={busy}
            onChange={(event) => setDraft(event.target.value)} />
          <ActionButton type="submit" disabled={!draft.trim()} busy={busy}>Ajouter</ActionButton>
        </div>
      </form>
      {error && <StatusMessage tone="error" role="alert">La modification a échoué. Vérifiez les tags puis réessayez.</StatusMessage>}
    </section>
  );
}
