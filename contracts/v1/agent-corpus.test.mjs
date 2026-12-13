import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { decodeSearchRequest, decodeSearchResponse } from "../../src/frontend-contract.ts";
import { IndexingProgressTracker } from "../../src/indexing-progress.ts";

const examples = new URL("./examples/", import.meta.url);
const corpus = JSON.parse(readFileSync(new URL("agent-corpus.json", examples), "utf8"));
const registry = JSON.parse(readFileSync(new URL("./error-codes.json", import.meta.url), "utf8"));

function assertUnique(rows, key) {
  const ids = rows.map((row) => row[key]);
  assert.ok(ids.every((id) => typeof id === "string" && id.length > 0), key);
  assert.equal(new Set(ids).size, ids.length, key);
  return new Set(ids);
}

test("les références du catalogue et des réponses désignent des entités du corpus", () => {
  const { catalog, sources, people, thumbnails, frontend } = corpus;
  assert.equal(catalog.version, 1);
  const sourceIds = assertUnique(catalog.sources, "source_id");
  const photoIds = assertUnique(catalog.photos, "photo_id");
  const contentIds = assertUnique(catalog.contents, "content_id");
  const thumbnailRefs = assertUnique(thumbnails, "thumbnail_ref");
  assert.deepEqual(assertUnique(sources, "source_id"), sourceIds);
  assertUnique(catalog.files, "file_id");
  assertUnique(catalog.analyses, "analysis_id");
  assertUnique(catalog.corrections, "correction_id");
  assertUnique(people, "id");
  for (const file of catalog.files) {
    assert.ok(sourceIds.has(file.source_id));
    assert.ok(photoIds.has(file.photo_id));
    assert.ok(contentIds.has(file.content_id));
  }
  for (const analysis of catalog.analyses) assert.ok(contentIds.has(analysis.content_id));
  for (const correction of catalog.corrections) assert.ok(photoIds.has(correction.photo_id));
  for (const person of people) assert.ok(person.photo_ids.every((id) => photoIds.has(id)));
  for (const { request, response } of frontend.get_photo) {
    const photo = catalog.photos.find(({ photo_id }) => photo_id === request.params.photo_id);
    assert.ok(photo);
    assert.equal(response.id, request.id);
    assert.equal(response.version, request.version);
    assert.equal(response.result.photo_id, photo.photo_id);
    assert.equal(response.result.annotation_revision, photo.annotation_revision);
    assert.ok(thumbnailRefs.has(response.result.thumbnail_ref));
  }
  for (const { request, response } of frontend.search) {
    const decoded = decodeSearchResponse(response, decodeSearchRequest(request).id);
    for (const item of decoded.result.items) {
      assert.ok(photoIds.has(item.photo_id));
      const { result } = frontend.get_photo.find(({ response }) => response.result.photo_id === item.photo_id).response;
      assert.equal(item.thumbnail_ref, result.thumbnail_ref);
    }
  }
  for (const thumbnail of thumbnails) {
    assert.match(thumbnail.asset, /^agent-thumbnail-[a-z]+\.svg$/u);
    assert.match(readFileSync(new URL(thumbnail.asset, examples), "utf8"), /^<svg\b/u);
  }
});

test("la recherche garde l’ambiguïté jusqu’à la sélection et respecte la suppression de date", () => {
  const [unresolved, edited] = corpus.frontend.search;
  const first = decodeSearchResponse(unresolved.response, decodeSearchRequest(unresolved.request).id).result;
  assert.deepEqual(first.filters.person_ids, ["person-paul"]);
  const candidates = corpus.people.filter((person) => person.label.startsWith("Marie "));
  assert.deepEqual(first.suggestions, [{
    kind: "person",
    label: "Marie",
    candidates: candidates.map(({ id, label }) => ({ id, label })),
  }]);
  const secondRequest = decodeSearchRequest(edited.request);
  const second = decodeSearchResponse(edited.response, secondRequest.id).result;
  assert.deepEqual(second.filters, secondRequest.params.filters);
  assert.deepEqual(second.filters.person_ids, ["person-marie-a", "person-paul"]);
  assert.equal(second.filters.dates, null);
  assert.deepEqual(second.suggestions, []);
  const matchingPhotos = corpus.catalog.photos.filter(({ photo_id }) =>
    second.filters.person_ids.every((id) => corpus.people.find((person) => person.id === id).photo_ids.includes(photo_id)),
  );
  assert.deepEqual(second.items.map(({ photo_id }) => photo_id), matchingPhotos.map(({ photo_id }) => photo_id));
});

test("une photo sans GPS reste visible et le NAS absent conserve la correction et sa miniature", () => {
  const [local, nas] = corpus.frontend.get_photo.map(({ response }) => response.result);
  const { items } = corpus.frontend.search[0].response.result;
  assert.equal(local.metadata.gps, null);
  assert.equal(local.metadata.place_id, null);
  assert.equal(items.find(({ photo_id }) => photo_id === local.photo_id).availability, "available");

  const file = corpus.catalog.files.find(({ photo_id }) => photo_id === nas.photo_id);
  const source = corpus.sources.find(({ source_id }) => source_id === file.source_id);
  assert.deepEqual([source.kind, source.state], ["unc", "offline"]);
  const correction = corpus.catalog.corrections.find(({ photo_id, field }) => photo_id === nas.photo_id && field === "place");
  assert.equal(nas.metadata.place_id, correction.value);
  assert.equal(items.find(({ photo_id }) => photo_id === nas.photo_id).availability, "source_offline");
  assert.equal(nas.preview_ref, null);
  const cached = corpus.thumbnails.find(({ thumbnail_ref }) => thumbnail_ref === nas.thumbnail_ref);
  assert.ok(readFileSync(new URL(cached.asset, examples)).length > 0);

  const tracker = new IndexingProgressTracker();
  for (const snapshot of corpus.indexing_progress) {
    assert.ok(corpus.sources.some(({ source_id }) => source_id === snapshot.source_id));
    assert.equal(tracker.accept(snapshot, "event").kind, "updated");
  }
  assert.deepEqual(tracker.trackedJobs(), ["j-local", "j-nas"]);
  const localSnapshots = corpus.indexing_progress.filter(({ job_id }) => job_id === "j-local");
  assert.deepEqual(localSnapshots.map(({ state }) => state), ["running", "completed"]);
  assert.equal(localSnapshots[0].stage, "thumbnails");
  const lastNas = corpus.indexing_progress.filter(({ source_id }) => source_id === source.source_id).at(-1);
  assert.equal(lastNas.state, "waiting_source");
  const { error } = corpus.diagnostics.find(({ job_id }) => job_id === lastNas.job_id);
  assert.equal(error.code, "SOURCE_OFFLINE");
  assert.deepEqual({ message: error.message, retryable: error.retryable }, registry[error.code]);
});
