import { decodeSearchResponse, frontendVersion, type Request, type SearchPage, type SearchParams } from './frontend-contract.ts';

export type SearchTransport = (request: Request<SearchParams>) => Promise<unknown>;
type Criteria = { query: string } | { filters: SearchPage['filters']; visual_text: string };
export type SearchState =
  | { status: 'idle' }
  | { status: 'pending'; page?: SearchPage; criteria: Criteria }
  | { status: 'ready'; page: SearchPage; criteria: Criteria }
  | { status: 'error'; page?: SearchPage; criteria: Criteria };

export function createLibrarySearch(transport: SearchTransport, publish: (state: SearchState) => void) {
  let generation = 0;

  function reset() {
    generation += 1;
    publish({ status: 'idle' });
  }

  async function run(criteria: Criteria, { previous, draft }: { previous?: SearchPage; draft?: SearchPage } = {}) {
    if ('query' in criteria && !criteria.query) {
      reset();
      return;
    }

    const active = ++generation;
    const id = crypto.randomUUID();
    const displayed = previous ?? draft;
    publish({ status: 'pending', page: displayed, criteria });
    try {
      const request: Request<SearchParams> = {
        version: frontendVersion,
        id,
        params: { ...criteria, limit: 60, cursor: previous?.next_cursor },
      };
      const value = await transport(request);
      if (active !== generation) return;
      const response = decodeSearchResponse(value, id);
      if (!response.result) {
        publish({ status: 'error', page: displayed, criteria });
        return;
      }
      const page = {
        ...response.result,
        suggestions: 'filters' in criteria ? displayed?.suggestions ?? [] : response.result.suggestions,
      };
      if (!previous) {
        publish({ status: 'ready', page, criteria });
        return;
      }
      const items = new Map(previous.items.map((item) => [item.photo_id, item]));
      for (const item of page.items) items.set(item.photo_id, item);
      publish({ status: 'ready', page: { ...page, items: Array.from(items.values()) }, criteria });
    } catch {
      if (active === generation) publish({ status: 'error', page: displayed, criteria });
    }
  }

  return {
    submit: (query: string) => run({ query: query.trim() }),
    edit: (filters: SearchPage['filters'], page: SearchPage, handled?: SearchPage['suggestions'][number]) =>
      run(
        { filters, visual_text: page.visual_text },
        { draft: {
          ...page,
          filters,
          items: [],
          next_cursor: null,
          suggestions: page.suggestions.filter((suggestion) => suggestion !== handled),
        } },
      ),
    loadMore: (criteria: Criteria, page: SearchPage) => run(criteria, { previous: page }),
    reset,
  };
}
