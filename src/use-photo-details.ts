import { useEffect, useState } from 'react';
import type { DetailLookup, PhotoDetails } from './photo-details';

export function usePhotoDetails(lookup?: DetailLookup, id?: string) {
  const [result, setResult] = useState<{ id: string; read: DetailLookup; details?: PhotoDetails }>();
  useEffect(() => {
    if (!lookup || !id) return;
    let active = true;
    void lookup(id).then(
      (details) => { if (active) setResult({ id, read: lookup, details }); },
      () => { if (active) setResult({ id, read: lookup }); },
    );
    return () => { active = false; };
  }, [lookup, id]);
  return result?.id === id && result?.read === lookup ? result : undefined;
}
