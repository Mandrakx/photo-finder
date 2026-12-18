
import assert from 'node:assert/strict';
import test from 'node:test';
import { folderCheck, setFolderCheck } from '../src/folder-selection.ts';

test('folder selection inherits, excludes subtrees and restores uniform selection', () => {
  let rules = setFolderCheck([], [], true);
  assert.equal(folderCheck(['A', 'autre'], rules), true);
  rules = setFolderCheck(['A', 'privé'], rules, false);
  assert.equal(folderCheck([], rules), 'mixed');
  assert.equal(folderCheck(['A'], rules), 'mixed');
  assert.equal(folderCheck(['A', 'privé', 'enfant'], rules), false);
  assert.equal(folderCheck(['B'], rules), true);
  rules = setFolderCheck(['A', 'privé', 'enfant'], rules, true);
  assert.equal(folderCheck(['A', 'privé'], rules), 'mixed');
  rules = setFolderCheck(['A'], rules, true);
  assert.equal(folderCheck([], rules), true);
  assert.equal(rules.length, 1);
  assert.deepEqual(setFolderCheck([], rules, false), []);
});

test('picking only one child marks its ancestors partial', () => {
  const rules = setFolderCheck(['Images', 'A'], [], true);
  assert.equal(folderCheck([], rules), 'mixed');
  assert.equal(folderCheck(['Images'], rules), 'mixed');
  assert.equal(folderCheck(['Images', 'B'], rules), false);
});
