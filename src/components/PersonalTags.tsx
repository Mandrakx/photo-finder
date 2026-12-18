import { useState } from 'react';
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

  async function change(tag: string, add: boolean) {
    if (busy || !tag) return;
    setBusy(true);
    setError(false);
    try {
      await onChange(tag, add);
      if (add) setDraft('');
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="mt-4 grid gap-2" aria-labelledby="personal-tags-heading">
      <h3 id="personal-tags-heading" className="font-semibold">Tags personnels</h3>
      {tags.length ? (
        <ul className="grid gap-2">
          {tags.map((tag) => (
            <li key={tag} className="flex flex-wrap items-center gap-2">
              <ActionButton className="max-w-full break-words" aria-label={`Filtrer par le tag personnel exact ${tag}`}
                onClick={() => onFilter(tag)}>{tag}</ActionButton>
              <ActionButton variant="danger" disabled={busy} aria-label={`Retirer le tag personnel ${tag}`}
                onClick={() => void change(tag, false)}>Retirer</ActionButton>
            </li>
          ))}
        </ul>
      ) : <p className="library-muted">Aucun</p>}
      <form className="grid gap-2 justify-items-start" onSubmit={(event) => {
        event.preventDefault();
        void change(draft.trim(), true);
      }}>
        <label htmlFor="personal-tag-input">Nouveau tag personnel</label>
        <input id="personal-tag-input" className="library-field w-full" value={draft} readOnly={busy}
          onChange={(event) => setDraft(event.target.value)} />
        <ActionButton type="submit" disabled={!draft.trim() || busy}>Ajouter</ActionButton>
      </form>
      {error && <StatusMessage tone="error" role="alert">La modification a échoué. Vérifiez les tags puis réessayez.</StatusMessage>}
    </section>
  );
}
