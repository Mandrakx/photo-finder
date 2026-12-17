import { useEffect, useState } from 'react';
import type { DetailLookup, PhotoDetails } from './photo-details';

type SheetUpdate = { read: DetailLookup; details?: PhotoDetails };

export function usePhotoDetails(lookup?: DetailLookup, id?: string, update?: SheetUpdate) {
  const [result, setResult] = useState<{ id: string; read: DetailLookup; details?: PhotoDetails }>();
  useEffect(() => {
    if (!lookup || !id) return;
    if (update?.read === lookup && update.details?.photo_id === id) {
      setResult({ id, read: lookup, details: update.details });
      return;
    }
    let active = true;
    void lookup(id).then(
      (details) => { if (active) setResult({ id, read: lookup, details }); },
      () => { if (active) setResult({ id, read: lookup }); },
    );
    return () => { active = false; };
  }, [lookup, id, update]);
  return result?.id === id && result?.read === lookup ? result : undefined;
}
