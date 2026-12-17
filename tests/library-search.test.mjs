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

test('empty text requests the catalog; an exact imported keyword occupies the V1 objects filter', async () => {
  const { search, pending, states } = harness();
  const catalog = search.submit('  ');
  assert.equal(pending[0].request.params.query, '');
  respond(pending[0]);
  await catalog;
  const filtered = search.submit('  ete sable  ', '  Plage  ');
  assert.deepEqual(pending[1].request.params, {
    filters: { person_ids: [], objects: ['Plage'] }, visual_text: 'ete sable', limit: 60, cursor: undefined,
  });
  respond(pending[1]);
  await filtered;
  assert.equal(states.at(-1).status, 'ready');
});

test('a late import refresh cannot replace a new query; final refresh retains the loaded pages', async () => {
  const { search, pending, states } = harness();
  const initial = search.submit('');
  respond(pending[0]);
  await initial;
  const refresh = search.refresh();
  const newer = search.submit('Appareil');
  respond(pending[2]);
  await newer;
  const more = search.loadMore(states.at(-1).criteria, states.at(-1).page);
  respond(pending[3], 1);
  await more;
  respond(pending[1], 1);
  await refresh;
  const shown = states.at(-1);
  assert.equal(shown.criteria.query, 'Appareil');
  assert.equal(shown.page.items.length, 2);

  const finalRefresh = search.refresh(true);
  assert.equal(pending[4].request.params.query, 'Appareil');
  respond(pending[4]);
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(pending[5].request.params.cursor, 'page_2');
  respond(pending[5], 1);
  await finalRefresh;
  assert.deepEqual(states.at(-1).page.items.map((row) => row.photo_id), ['photo_1', 'photo_2']);
});

test('a tile and its sheet share one read and reject details for a different photo', async () => {
  const { createDetailLookup } = await import('../src/photo-details.ts');
  const pending = [];
  const read = createDetailLookup((id) => new Promise((resolve) => pending.push({ id, resolve })));
  const tile = read('photo_1');
  assert.equal(tile, read('photo_1'));
  pending[0].resolve({ photo_id: 'photo_2', model: 'Synth', name: 'other.jpg', keywords: [] });
  await assert.rejects(tile);
  const retry = read('photo_1');
  assert.equal(pending.length, 2);
  const details = { photo_id: 'photo_1', name: 'IMG_42.jpg', model: 'Synth', keywords: ['Été'],
    imported_keywords: ['Été'], personal_keywords: [], personal_text: null, annotation_revision: 0 };
  pending[1].resolve(details);
  assert.deepEqual(await retry, details);
  assert.equal(await read('photo_1'), details);
  const edited = { ...details, personal_keywords: ['Rivière'], keywords: ['Rivière', 'Été'], annotation_revision: 1 };
  assert.equal(read.accept('photo_1', edited), edited);
  assert.equal(await read('photo_1'), edited);
  const annotated = { ...edited, personal_text: 'Promenade sur le sable', annotation_revision: 2 };
  assert.equal(read.accept('photo_1', annotated), annotated);
  assert.equal(await read('photo_1'), annotated);
  read.invalidate('photo_1');
  const reopened = read('photo_1');
  pending[2].resolve(details);
  assert.equal(await reopened, details);
});
