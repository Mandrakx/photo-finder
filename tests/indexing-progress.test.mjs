import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { IndexingProgressTracker, isIndexingProgress } from "../src/indexing-progress.ts";

const examples = JSON.parse(readFileSync(new URL(
  "../contracts/v1/examples/indexing-progress.json", import.meta.url,
), "utf8"));
const [initial, waiting, paused, nasRunning, resumed, finished, nasFinished] = examples;

test("tracks interleaved jobs and preserves failures at completion", () => {
  const tracker = new IndexingProgressTracker();
  for (const snapshot of examples) {
    assert.deepEqual(tracker.accept(snapshot, "event"), { kind: "updated", snapshot });
  }
  assert.equal(initial.total, null);
  assert.equal(waiting.state, "waiting_source");
  assert.equal(paused.state, "paused");
  assert.equal(nasRunning.state, "running");
  assert.equal(resumed.state, "running");
  assert.equal(finished.state, "completed");
  assert.equal(finished.failed, 1);
  assert.equal(nasFinished.state, "completed");
  assert.deepEqual(tracker.trackedJobs(), ["j-local", "j-nas"]);
});

test("requests a refresh for a gap and ignores stale events and snapshots", () => {
  const tracker = new IndexingProgressTracker();
  assert.equal(tracker.accept(initial, "event").kind, "updated");
  assert.equal(tracker.accept(waiting, "event").kind, "updated");
  assert.deepEqual(tracker.accept(resumed, "event"), { kind: "refresh", snapshot: resumed });
  assert.equal(tracker.accept(paused, "event").kind, "ignored");
  assert.equal(tracker.accept(resumed, "event").kind, "ignored");
  assert.equal(tracker.accept(paused, "get_job").kind, "ignored");
  assert.equal(tracker.accept({ ...finished, source_id: waiting.source_id }, "get_job").kind, "ignored");
  assert.deepEqual(tracker.trackedJobs(), ["j-local", "j-nas"]);
  assert.equal(tracker.accept(finished, "get_job").kind, "updated");
  assert.equal(tracker.accept(nasFinished, "get_job").kind, "updated");
});

test("requests a refresh on joining an already advanced event stream", () => {
  const tracker = new IndexingProgressTracker();
  assert.equal(tracker.accept(resumed, "event").kind, "refresh");
  assert.equal(tracker.accept(finished, "event").kind, "updated");
});

test("rejects malformed or inconsistent payloads", () => {
  for (const payload of [
    { ...initial, version: 2 },
    { ...initial, job_id: "job\n" },
    { ...initial, source_id: "C:\\photo" },
    { ...initial, sequence: 0 },
    { ...initial, sequence: Number.MAX_SAFE_INTEGER + 1 },
    { ...initial, state: "cancelled" },
    { ...initial, stage: "unknown" },
    { ...initial, completed: -1 },
    { ...initial, failed: 0.5 },
    { ...resumed, total: null },
    { ...resumed, total: 5 },
    { ...initial, path: "photo.jpg" },
    { ...initial, total: undefined },
  ]) {
    assert.equal(isIndexingProgress(payload), false, JSON.stringify(payload));
  }
});
