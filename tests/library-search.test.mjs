import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { createLibrarySearch } from '../src/library-search.ts';

const examples = JSON.parse(readFileSync(new URL('../contracts/v1/examples/frontend-search.json', import.meta.url), 'utf8'));

function harness() {
  const pending = [];
  const states = [];
  const search = createLibrarySearch(
    (request) => new Promise((resolve, reject) => pending.push({ request, resolve, reject })),
    (state) => states.push(state),
  );
  return { search, pending, states };
}

function respond(item, example = 0) {
  item.resolve({ ...examples[example].response, id: item.request.id });
}

test('a late response cannot replace newer French search results', async () => {
  const { search, pending, states } = harness();
  const first = search.submit('  Été en Bretagne  ');
  assert.equal(pending[0].request.params.query, 'Été en Bretagne');
  const second = search.submit('Marie à Rome');
  assert.notEqual(pending[0].request.id, pending[1].request.id);

  respond(pending[1], 1);
  await second;
  const latest = states.at(-1);
  assert.equal(latest.status, 'ready');
  assert.equal(latest.page.items[0].photo_id, 'photo_2');
  respond(pending[0]);
  await first;
  assert.equal(states.at(-1), latest);
});

test('reset invalidates in-flight work and errors never expose raw IPC details', async () => {
  const { search, pending, states } = harness();
  const first = search.submit('plage');
  search.reset();
  pending[0].reject('diagnostic interne');
  await first;
  assert.deepEqual(states.at(-1), { status: 'idle' });

  const second = search.submit('forêt');
  pending[1].resolve(examples[0].response);
  await second;
  assert.deepEqual(states.at(-1), { status: 'error', page: undefined, criteria: { query: 'forêt' } });
});

test('pagination sends the active cursor and retains previous photos', async () => {
  const { search, pending, states } = harness();
  const first = search.submit('Marie à Rome');
  respond(pending[0]);
  await first;
  const page = states.at(-1).page;
  const second = search.loadMore(states.at(-1).criteria, page);
  assert.equal(pending[1].request.params.cursor, 'page_2');
  respond(pending[1], 1);
  await second;
  assert.deepEqual(states.at(-1).page.items.map((photo) => photo.photo_id), ['photo_1', 'photo_2']);
  assert.equal(states.at(-1).page.next_cursor, null);
});

test('editing one filter preserves the others, keeps unresolved choices and restarts pagination', async () => {
  const { search, pending, states } = harness();
  const first = search.submit('Marie à Rome en 2019 avec un vélo');
  respond(pending[0]);
  await first;
  const page = states.at(-1).page;
  const filters = { ...page.filters, dates: null };
  const next = search.edit(filters, page);
  assert.deepEqual(pending[1].request.params, {
    filters, visual_text: 'avec un vélo', limit: 60, cursor: undefined,
  });
  pending[1].resolve({
    version: 1,
    id: pending[1].request.id,
    result: { ...page, filters, suggestions: [], items: [], next_cursor: null },
  });
  await next;
  assert.equal(states.at(-1).status, 'ready');
  assert.deepEqual(states.at(-1).page.filters, filters);
  assert.deepEqual(states.at(-1).page.suggestions, page.suggestions);
  assert.deepEqual(states.at(-1).page.items, []);

  const ambiguous = page.suggestions[0];
  const confirmed = { ...filters, person_ids: [ambiguous.candidates[0].id] };
  const confirmation = search.edit(confirmed, states.at(-1).page, ambiguous);
  pending[2].resolve({
    version: 1,
    id: pending[2].request.id,
    result: { ...page, filters: confirmed, suggestions: [], next_cursor: null },
  });
  await confirmation;
  assert.deepEqual(states.at(-1).page.filters, confirmed);
  assert.deepEqual(states.at(-1).page.suggestions, []);
});
