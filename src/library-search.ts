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
  let state: SearchState = { status: 'idle' };
  let refreshing = false;

  function update(next: SearchState) {
    state = next;
    publish(next);
  }
  function reset() {
    generation += 1;
    update({ status: 'idle' });
  }

  async function fetchPage(criteria: Criteria, cursor?: string | null) {
    const id = crypto.randomUUID();
    const response = decodeSearchResponse(await transport({
      version: frontendVersion, id, params: { ...criteria, limit: 60, cursor },
    }), id);
    if (!response.result) throw new Error('Search unavailable');
    return response.result;
  }

  function merge(previous: SearchPage | undefined, next: SearchPage) {
    const items = new Map(previous?.items.map((item) => [item.photo_id, item]));
    for (const item of next.items) items.set(item.photo_id, item);
    return { ...next, items: Array.from(items.values()) };
  }

  async function run(criteria: Criteria, { previous, draft }: { previous?: SearchPage; draft?: SearchPage } = {}) {
    const active = ++generation;
    const displayed = previous ?? draft;
    update({ status: 'pending', page: displayed, criteria });
    try {
      const result = await fetchPage(criteria, previous?.next_cursor);
      if (active !== generation) return;
      const page = merge(previous, result);
      if ('filters' in criteria) page.suggestions = displayed?.suggestions ?? [];
      update({ status: 'ready', page, criteria });
    } catch {
      if (active === generation) update({ status: 'error', page: displayed, criteria });
    }
  }

  // Read committed pages during an import without clearing the gallery or moving its cursor.
  async function refresh(final = false) {
    if (state.status === 'idle' || (!final && (refreshing || state.status === 'pending'))) return;
    const { criteria, page: previous } = state;
    const active = ++generation;
    refreshing = true;
    try {
      let page = merge(undefined, await fetchPage(criteria));
      const seen = new Set<string>();
      while (active === generation && page.items.length < (previous?.items.length ?? 0)
          && page.next_cursor && !seen.has(page.next_cursor)) {
        seen.add(page.next_cursor);
        page = merge(page, await fetchPage(criteria, page.next_cursor));
      }
      if (active !== generation) return;
      if ('filters' in criteria) page.suggestions = previous?.suggestions ?? [];
      update({ status: 'ready', criteria, page });
    } catch {
      if (active === generation) update({ status: 'error', criteria, page: previous });
    } finally {
      refreshing = false;
    }
  }

  return {
    submit: (query: string, exactKeyword = '') => {
      const keyword = exactKeyword.trim();
      return keyword
        ? run({ filters: { person_ids: [], objects: [keyword] }, visual_text: query.trim() })
        : run({ query: query.trim() });
    },
    people: (personIds: string[]) => run({ filters: { person_ids: personIds, objects: [] }, visual_text: '' }),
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
    refresh,
  };
}
