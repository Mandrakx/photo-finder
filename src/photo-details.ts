export type PhotoDetails = {
  photo_id: string;
  name: string;
  model: string | null;
  keywords: string[];
  imported_keywords: string[];
  personal_keywords: string[];
  personal_text: string | null;
  annotation_revision: number;
};
export type DetailLookup = (photoId: string) => Promise<PhotoDetails>;
export type UpdatePersonalText = (photoId: string, expectedRevision: number, text: string) => Promise<PhotoDetails>;
export type UpdatePersonalTag = (photoId: string, expectedRevision: number, tag: string, add: boolean) => Promise<PhotoDetails>;

function decodeDetails(id: string, value: unknown): PhotoDetails {
  const row = value as Partial<PhotoDetails> | null;
  const strings = (list: unknown) => Array.isArray(list) && list.every((word) => typeof word === 'string');
  if (!row || row.photo_id !== id || typeof row.name !== 'string'
      || !(row.model === null || typeof row.model === 'string') || !strings(row.keywords)
      || !strings(row.imported_keywords) || !strings(row.personal_keywords)
      || !(row.personal_text === null || typeof row.personal_text === 'string')
      || typeof row.annotation_revision !== 'number' || !Number.isSafeInteger(row.annotation_revision)
      || row.annotation_revision < 0) {
    throw new Error('Invalid photo details');
  }
  return row as PhotoDetails;
}

export function createDetailLookup(read: (id: string) => Promise<unknown>) {
  // Grid tiles and the open sheet share pending requests. Only a few pages remain cached.
  const entries = new Map<string, Promise<PhotoDetails>>();
  const lookup: DetailLookup = (id) => {
    const cached = entries.get(id);
    if (cached) return cached;
    const result = read(id).then((value) => decodeDetails(id, value)).catch((error: unknown) => {
      if (entries.get(id) === result) entries.delete(id);
      throw error;
    });
    if (entries.size >= 300) entries.delete(entries.keys().next().value!);
    entries.set(id, result);
    return result;
  };
  return Object.assign(lookup, {
    invalidate: (id: string) => entries.delete(id),
    accept: (id: string, value: unknown) => {
      const details = decodeDetails(id, value);
      if (entries.has(id)) entries.set(id, Promise.resolve(details));
      return details;
    },
  });
}
