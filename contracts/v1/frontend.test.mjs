import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { decodeSearchRequest, decodeSearchResponse } from "../../src/frontend-contract.ts";

const examples = JSON.parse(readFileSync(new URL("./examples/frontend-search.json", import.meta.url), "utf8"));

test("les mêmes pages synthétiques sont lisibles par le client et le moteur", () => {
  for (const { request, response } of examples) {
    assert.deepEqual(decodeSearchRequest(request), request);
    assert.deepEqual(decodeSearchResponse(response, request.id), response);
  }
  assert.equal(examples[0].response.result.next_cursor, examples[1].request.params.cursor);
  assert.notEqual(examples[0].response.result.items[0].photo_id, examples[1].response.result.items[0].photo_id);
  assert.equal(examples[1].response.result.next_cursor, null);
  assert.equal(examples[2].request.params.filters.place_id, null);
});

test("une version inconnue, un mode mixte ou une réponse invalide sont refusés", () => {
  const { request, response } = examples[0];
  assert.throws(() => decodeSearchRequest({ ...request, version: 2 }), { code: "VERSION_MISMATCH" });
  assert.throws(() => decodeSearchResponse({ ...response, version: 2 }, request.id), { code: "VERSION_MISMATCH" });
  assert.throws(() => decodeSearchRequest({ ...request, params: { ...request.params, visual_text: "vélo" } }),
    { code: "INVALID_REQUEST" });
  assert.throws(() => decodeSearchResponse(response, "autre"), { code: "INVALID_REQUEST" });
  const { next_cursor, ...incomplete } = response.result;
  assert.throws(() => decodeSearchResponse({ ...response, result: incomplete }, request.id), { code: "INVALID_REQUEST" });
  const registry = JSON.parse(readFileSync(new URL("./error-codes.json", import.meta.url), "utf8"));
  const error = { code: "REVISION_CONFLICT", ...registry.REVISION_CONFLICT, correlation_id: "synthetique" };
  assert.deepEqual(decodeSearchResponse({ version: 1, id: request.id, error }, request.id).error, error);
  assert.throws(() => decodeSearchResponse({ ...response, error }, request.id), { code: "INVALID_REQUEST" });
});
