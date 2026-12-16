export type PhotoDetails = { photo_id: string; name: string; model: string | null; keywords: string[] };
export type DetailLookup = (photoId: string) => Promise<PhotoDetails>;

export function createDetailLookup(read: (id: string) => Promise<unknown>): DetailLookup {
  // Grid tiles and the open sheet share pending requests. Only a few pages remain cached.
  const entries = new Map<string, Promise<PhotoDetails>>();
  return (id) => {
    const cached = entries.get(id);
    if (cached) return cached;
    const result = read(id).then((value) => {
      const row = value as Partial<PhotoDetails> | null;
      if (!row || row.photo_id !== id || typeof row.name !== 'string'
          || !(row.model === null || typeof row.model === 'string') || !Array.isArray(row.keywords)
          || !row.keywords.every((word) => typeof word === 'string')) {
        throw new Error('Invalid photo details');
      }
      return row as PhotoDetails;
    }).catch((error: unknown) => {
      if (entries.get(id) === result) entries.delete(id);
      throw error;
    });
    if (entries.size >= 300) entries.delete(entries.keys().next().value!);
    entries.set(id, result);
    return result;
  };
}
