import { decodeSearchResponse, frontendVersion, type Request, type SearchPage, type SearchParams } from './frontend-contract.ts';

export type SearchTransport = (request: Request<SearchParams>) => Promise<unknown>;
export type SearchState =
  | { status: 'idle' }
  | { status: 'pending'; page?: SearchPage }
  | { status: 'ready'; page: SearchPage }
  | { status: 'error'; page?: SearchPage };

export function createLibrarySearch(transport: SearchTransport, publish: (state: SearchState) => void) {
  let generation = 0;

  function reset() {
    generation += 1;
    publish({ status: 'idle' });
  }

  async function submit(query: string, previous?: SearchPage) {
    if (!query.trim()) {
      reset();
      return;
    }

    const active = ++generation;
    const id = crypto.randomUUID();
    publish({ status: 'pending', page: previous });
    try {
      const request: Request<SearchParams> = {
        version: frontendVersion,
        id,
        params: { query: query.trim(), limit: 60, cursor: previous?.next_cursor },
      };
      const value = await transport(request);
      if (active !== generation) return;
      const response = decodeSearchResponse(value, id);
      if (!response.result) {
        publish({ status: 'error', page: previous });
        return;
      }
      const page = response.result;
      if (!previous) {
        publish({ status: 'ready', page });
        return;
      }
      const items = new Map(previous.items.map((item) => [item.photo_id, item]));
      for (const item of page.items) items.set(item.photo_id, item);
      publish({ status: 'ready', page: { ...page, items: Array.from(items.values()) } });
    } catch {
      if (active === generation) publish({ status: 'error', page: previous });
    }
  }

  return { submit, reset };
}
