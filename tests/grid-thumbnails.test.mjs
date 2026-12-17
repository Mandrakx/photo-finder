import assert from 'node:assert/strict';
import { setImmediate } from 'node:timers/promises';
import { test } from 'node:test';
import { createPhotoImageLoader } from '../src/photo-image-loader.ts';

test('scrolling discards queued and late results while active tiles retain the right bytes', async () => {
  const reads = new Map();
  const load = createPhotoImageLoader((id) => new Promise((resolve, reject) => {
    reads.set(id, { resolve, reject });
  }));
  const urls = new Map();
  const tile = (id) => load(id, (url) => urls.set(id, url));
  const leaveRed = tile('red');
  const leaveBlue = tile('blue');
  const leaveBroken = tile('broken');
  const leaveSkipped = tile('skipped');
  const leaveGreen = tile('green');
  assert.deepEqual([...reads.keys()], ['red', 'blue', 'broken']);
  leaveSkipped();
  leaveRed();
  reads.get('blue').resolve(new Blob(['blue']));
  await setImmediate();
  assert.deepEqual([...reads.keys()], ['red', 'blue', 'broken', 'green']);
  reads.get('green').resolve(new Blob(['green']));
  reads.get('broken').reject(new Error('unreadable'));
  reads.get('red').resolve(new Blob(['red']));
  await setImmediate();
  assert.equal(urls.has('skipped'), false);
  assert.equal(urls.has('red'), false);
  assert.equal(urls.get('broken'), null);
  for (const id of ['green', 'blue']) {
    assert.equal(await (await fetch(urls.get(id))).text(), id);
  }
  leaveBlue();
  leaveGreen();
  leaveBroken();
  await assert.rejects(fetch(urls.get('blue')));
  await assert.rejects(fetch(urls.get('green')));
});
