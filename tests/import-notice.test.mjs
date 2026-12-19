import assert from 'node:assert/strict';
import test from 'node:test';
import { completedImportMessage } from '../src/import-notice.ts';

test('completed imports display the number of read problems', () => {
  assert.equal(completedImportMessage('Album', 0), 'Import terminé pour Album.');
  assert.equal(completedImportMessage('Album', 1), 'Import terminé avec 1 problème pour Album.');
  assert.equal(completedImportMessage('Album', 2), 'Import terminé avec 2 problèmes pour Album.');
});
