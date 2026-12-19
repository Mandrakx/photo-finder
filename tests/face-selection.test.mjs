import assert from 'node:assert/strict';
import test from 'node:test';
import { createFaceSelection } from '../src/use-face-selection.ts';

const faces = [
  { face_id: 'a', photo_id: 'p1', group_id: 'g1' },
  { face_id: 'b', photo_id: 'p2', group_id: 'g1' },
  { face_id: 'c', photo_id: 'p3', group_id: 'g2' },
  { face_id: 'd', photo_id: 'p4', group_id: 'g2' },
  { face_id: 'e', photo_id: 'p1', group_id: null },
];

function setup(t) {
  const selection = createFaceSelection(faces);
  const targetWindow = new EventTarget();
  t.after(selection.connect(targetWindow));
  const cards = new Map(faces.map(({ face_id }, index) => {
    const left = index * 20;
    const card = {
      closest: () => card,
      dataset: { faceSelectionId: face_id },
      getBoundingClientRect: () => ({ left, top: 10, right: left + 10, bottom: 20, width: 10, height: 10 }),
    };
    return [face_id, card];
  }));
  const grid = { closest: () => null, querySelectorAll: () => [...cards.values()] };

  function pointer(options) {
    return { button: 0, buttons: 1, pointerId: 1, pointerType: 'mouse', ...options };
  }

  function cardEvent(id, handler, options) {
    const card = cards.get(id);
    selection.getCardProps(id)[handler](pointer({ target: card, currentTarget: card, ...options }));
  }

  return {
    selection,
    snapshot: selection.getSnapshot,
    check(ids, distinctPhotoCount) {
      const { selectedIds, summary } = selection.getSnapshot();
      assert.deepEqual(selectedIds, new Set(ids));
      assert.deepEqual(summary, { faceCount: ids.length, distinctPhotoCount });
    },
    down: (id, options) => cardEvent(id, 'onPointerDown', options),
    enter: (id, options) => cardEvent(id, 'onPointerEnter', options),
    clickEvent: (id, detail) => cardEvent(id, 'onClick', { detail }),
    key(key, id, options = {}) {
      const element = id ? cards.get(id) : grid;
      const event = {
        key, target: element, currentTarget: element, defaultPrevented: false,
        preventDefault() { this.defaultPrevented = true; },
        ...options,
      };
      if (id) selection.getCardProps(id).onKeyDown(event);
      selection.gridProps.onKeyDown(event);
      return event.defaultPrevented;
    },
    blankDown(clientX, clientY, options) {
      selection.gridProps.onPointerDown(pointer({
        target: grid, currentTarget: grid, clientX, clientY, ...options,
      }));
    },
    windowEvent(type, options) {
      targetWindow.dispatchEvent(Object.assign(new Event(type), pointer(options)));
    },
  };
}

test('a mouse click toggles once and a brush selects or deselects across sections', t => {
  const ui = setup(t);
  ui.down('a');
  ui.windowEvent('pointerup');
  ui.clickEvent('a', 1);
  ui.check(['a'], 1);
  ui.down('a');
  ui.windowEvent('pointerup');
  ui.clickEvent('a', 1);
  ui.check([], 0);

  ui.down('a');
  ui.enter('c');
  ui.enter('e');
  ui.enter('a');
  ui.check(['a', 'c', 'e'], 2);
  ui.windowEvent('pointerup', { pointerId: 2 });
  ui.enter('b');
  ui.windowEvent('pointerup');
  ui.enter('d');
  ui.check(['a', 'b', 'c', 'e'], 3);

  ui.down('e');
  ui.enter('a');
  ui.enter('d');
  ui.windowEvent('pointerup');
  ui.check(['b', 'c'], 2);
});

test('the brush ends when the left button is gone, on pointer cancellation or on blur', t => {
  const ui = setup(t);
  ui.down('a', { button: 2, buttons: 2 });
  ui.check([], 0);
  ui.down('a');
  ui.enter('b', { buttons: 2 });
  ui.enter('c');
  ui.check(['a'], 1);
  ui.down('c');
  ui.windowEvent('pointercancel');
  ui.enter('d');
  ui.check(['a', 'c'], 2);
  ui.down('e');
  ui.windowEvent('blur');
  ui.enter('d');
  ui.check(['a', 'c', 'e'], 2);
});

test('Shift+click extends from the anchor in both directions across groups and isolated faces', t => {
  const ui = setup(t);
  ui.down('c');
  ui.windowEvent('pointerup');
  ui.down('e', { shiftKey: true });
  ui.windowEvent('pointerup');
  ui.check(['c', 'd', 'e'], 3);
  ui.down('a', { shiftKey: true });
  ui.windowEvent('pointerup');
  ui.check(['a', 'b', 'c', 'd', 'e'], 4);
});

test('keyboard activation, Shift+Enter, Ctrl+A, scoped inversion and Escape share the selection', t => {
  const ui = setup(t);
  assert.equal(ui.key('Enter', 'c'), true);
  ui.key('Enter', 'c', { repeat: true });
  ui.key('Enter', 'e', { shiftKey: true });
  ui.check(['c', 'd', 'e'], 3);
  assert.equal(ui.key('a', 'e', { ctrlKey: true }), true);
  ui.check(['a', 'b', 'c', 'd', 'e'], 4);
  ui.selection.invert(['a', 'a', 'e', 'absent']);
  ui.check(['b', 'c', 'd'], 3);
  ui.selection.selectAll(['e', 'c', 'absent']);
  ui.check(['b', 'c', 'd', 'e'], 4);
  ui.key('Escape', 'e');
  ui.check([], 0);
  ui.clickEvent('e', 0);
  ui.check(['e'], 1);
  ui.key(' ', 'a');
  ui.check(['e'], 1);
});

test('the marquee replaces the selection as its rectangle grows and shrinks', t => {
  const ui = setup(t);
  ui.selection.selectAll(['a']);
  ui.blankDown(94, 24);
  ui.windowEvent('pointermove', { clientX: 24, clientY: 3 });
  ui.check(['b', 'c', 'd', 'e'], 4);
  assert.deepEqual(ui.snapshot().marqueeStyle, {
    position: 'fixed', pointerEvents: 'none',
    outline: '1px solid var(--theme-accent)',
    backgroundColor: 'color-mix(in srgb, var(--theme-accent) 20%, transparent)',
    left: 24, top: 3, width: 70, height: 21,
  });
  ui.windowEvent('pointermove', { clientX: 76, clientY: 12 });
  ui.check(['e'], 1);
  ui.windowEvent('pointerup', { buttons: 0 });
  assert.equal(ui.snapshot().marqueeStyle, null);
  ui.windowEvent('pointermove', { clientX: 0, clientY: 0 });
  ui.check(['e'], 1);
});

for (const modifier of ['ctrlKey', 'metaKey']) {
  test(`the marquee with ${modifier} adds to its starting selection and Escape ends the gesture`, t => {
    const ui = setup(t);
    ui.selection.selectAll(['a']);
    ui.blankDown(94, 24, { [modifier]: true });
    ui.windowEvent('pointermove', { clientX: 44, clientY: 0 });
    ui.check(['a', 'c', 'd', 'e'], 3);
    ui.windowEvent('pointermove', { clientX: 75, clientY: 0 });
    ui.check(['a', 'e'], 1);
    ui.key('Escape');
    ui.check([], 0);
    assert.equal(ui.snapshot().marqueeStyle, null);
    ui.windowEvent('pointermove', { clientX: 0, clientY: 0 });
    ui.check([], 0);
  });
}

test('refresh preserves valid selections and uses the updated visual order and metadata', t => {
  const ui = setup(t);
  ui.key('Enter', 'e');
  ui.selection.selectAll(['b']);
  ui.selection.setFaces([faces[4], faces[2], { ...faces[0], photo_id: 'p5', group_id: 'g2' }]);
  ui.check(['e'], 1);
  ui.key('Enter', 'a', { shiftKey: true });
  ui.check(['a', 'c', 'e'], 3);
  assert.deepEqual(ui.snapshot().faceById.get('a'), { face_id: 'a', photo_id: 'p5', group_id: 'g2' });
  assert.equal(ui.snapshot().faceById.get('e').group_id, null);
});
