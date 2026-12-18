import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { createIndexingMonitor } from '../src/indexing-monitor.ts';

const examples = JSON.parse(readFileSync(new URL('../contracts/v1/examples/indexing-progress.json', import.meta.url), 'utf8'));
const [initial, waiting, paused, nasRunning, resumed, finished] = examples;

function harness(unfinished = []) {
  const subscriptions = [];
  const requests = [];
  const views = [];
  const monitor = createIndexingMonitor({
    async unfinished() { return unfinished; },
    async subscribe(receive) {
      const subscription = { receive, closed: false };
      subscriptions.push(subscription);
      return () => { subscription.closed = true; };
    },
    request(command, request) {
      return new Promise((resolve) => requests.push({ command, request, resolve }));
    },
  }, (view) => views.push(view));
  return { monitor, subscriptions, requests, views };
}

function reply(call, result) {
  call.resolve({ version: 1, id: call.request.id, result });
}

test('a fresh monitor restores paused jobs without a progress event', async () => {
  const { monitor, views, requests } = harness([paused]);
  await monitor.connect();
  assert.deepEqual(views.at(-1).jobs, [paused]);
  assert.equal(requests.length, 0);
});

test('a gap refreshes one job and keeps the more recent event', async () => {
  const { monitor, subscriptions, requests, views } = harness();
  await monitor.connect();
  const { receive } = subscriptions[0];
  receive(initial);
  receive(waiting);
  receive(resumed);
  assert.equal(requests.length, 1);
  assert.equal(requests[0].command, 'get_job');
  assert.equal(requests[0].request.params.job_id, initial.job_id);
  receive(finished);
  reply(requests[0], resumed);
  await Promise.resolve();
  assert.deepEqual(views.at(-1).jobs, [finished, waiting]);
});

test('pause and resume are explicit and cannot affect a different job', async () => {
  const { monitor, subscriptions, requests, views } = harness();
  await monitor.connect();
  const { receive } = subscriptions[0];
  receive(initial);
  receive(waiting);
  const pause = monitor.control('pause_job', initial.job_id);
  await monitor.control('resume_job', initial.job_id);
  assert.equal(requests.length, 1);
  reply(requests[0], paused);
  await pause;
  receive(nasRunning);
  assert.equal(requests.length, 1);
  assert.deepEqual(views.at(-1).jobs, [paused, nasRunning]);

  const resume = monitor.control('resume_job', initial.job_id);
  reply(requests[1], nasRunning);
  await resume;
  assert.deepEqual(views.at(-1).failures, [initial.job_id]);
  assert.deepEqual(views.at(-1).jobs, [paused, nasRunning]);
});

test('reconnect discards the old subscription and reloads the tracked jobs', async () => {
  const { monitor, subscriptions, requests, views } = harness();
  await monitor.connect();
  subscriptions[0].receive(initial);
  const reconnect = monitor.connect();
  await Promise.resolve();
  assert.equal(subscriptions[0].closed, true);
  subscriptions[0].receive(finished);
  assert.equal(requests.length, 1);
  assert.equal(requests[0].command, 'get_job');
  reply(requests[0], paused);
  await reconnect;
  assert.deepEqual(views.at(-1).jobs, [paused]);
  monitor.disconnect();
  assert.equal(subscriptions[1].closed, true);
});
