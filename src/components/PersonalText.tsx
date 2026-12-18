import { useState } from 'react';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

export function PersonalText({ text, onSave }: {
  text: string | null;
  onSave: (value: string) => Promise<void>;
}) {
  const [draft, setDraft] = useState<string>();
  const [status, setStatus] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle');
  const saved = text ?? '';
  const value = draft ?? saved;
  const busy = status === 'saving';

  async function save() {
    if (busy || value === saved) return;
    setStatus('saving');
    try {
      await onSave(value);
      setDraft(undefined);
      setStatus('saved');
    } catch {
      setStatus('error');
    }
  }

  return (
    <form className="library-detail-section justify-items-start" onSubmit={(event) => {
      event.preventDefault();
      void save();
    }}>
      <label className="font-semibold" htmlFor="personal-text-input">Texte personnel</label>
      <textarea id="personal-text-input" className="library-field w-full" rows={3}
        value={value} readOnly={busy} onChange={(event) => {
          setDraft(event.target.value);
          setStatus('idle');
        }} />
      <ActionButton variant="primary" type="submit" disabled={busy || value === saved} busy={busy}>Enregistrer le texte</ActionButton>
      {status === 'saved' && <StatusMessage tone="success">Texte personnel enregistré.</StatusMessage>}
      {status === 'error' && <StatusMessage tone="error" role="alert">L’enregistrement a échoué. Vérifiez le texte puis réessayez.</StatusMessage>}
    </form>
  );
}
