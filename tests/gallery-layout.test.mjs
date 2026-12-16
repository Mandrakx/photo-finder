import assert from "node:assert/strict";
import { test } from "node:test";
import { galleryLayout, galleryWindow, physicalOffset, ROW_STRIDE } from "../src/gallery-layout.ts";

test("the number of rendered rows depends on the viewport, including at the end of 500,000 entries", () => {
  const viewportHeight = 600;
  for (const width of [145, 420, 1200]) {
    const layout = galleryLayout(500_000, width);
    const start = galleryWindow(layout, -100, viewportHeight);
    assert.equal(start.firstRow, 0);
    assert(start.pastLastRow < 9);

    const end = galleryWindow(layout, layout.trackHeight - viewportHeight, viewportHeight);
    assert.equal(end.pastLastRow, layout.rows);
    assert(end.pastLastRow - end.firstRow < 10);
    assert.equal((layout.rows - 1) * ROW_STRIDE + end.positionShift, layout.trackHeight - ROW_STRIDE);
  }
});

test("single-column scrolling stays below the browser cap and reaches any middle row", () => {
  const height = 480;
  const layout = galleryLayout(500_000, 145);
  assert.equal(layout.columns, 1);
  assert(layout.height > layout.trackHeight);
  assert(layout.trackHeight < 30_000_000);
  const target = 248_732 * ROW_STRIDE;
  const window = galleryWindow(layout, physicalOffset(layout, target, height), height);
  assert(Math.abs(window.logical - target) < 0.001);
  assert(window.firstRow <= 248_732 && window.pastLastRow > 248_732);
});

test("responsive columns do not scale short lists or introduce nonexistent rows", () => {
  const height = 160;
  const layout = galleryLayout(10, 450);
  assert.equal(layout.columns, 2);
  assert.equal(layout.rows, 5);
  assert.equal(layout.height, layout.trackHeight);
  assert.equal(physicalOffset(layout, 300, height), 300);
  const singleRow = galleryLayout(1, 200);
  const range = galleryWindow(singleRow, 0, 400);
  assert.equal(range.firstRow, 0);
  assert.equal(range.pastLastRow, 1);
});
