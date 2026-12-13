import assert from "node:assert/strict";
import { test } from "node:test";
import { viewerImage, viewerPan } from "../src/viewer-image.ts";

const photo = { id: "p1", title: "Test", availability: "available", previewUrl: "preview", thumbnailUrl: "thumb" };

test("the viewer falls back to the thumbnail after a missing or failed preview", () => {
  assert.deepEqual(viewerImage(photo, new Set()), { kind: "preview", url: "preview" });
  assert.deepEqual(viewerImage(photo, new Set(["preview"])), { kind: "thumbnail", url: "thumb" });
  assert.equal(viewerImage(photo, new Set(["preview", "thumb"])), null);
});

test("an offline or missing original only uses the available thumbnail", () => {
  assert.deepEqual(viewerImage({ ...photo, availability: "source_offline" }, new Set()), {
    kind: "thumbnail",
    url: "thumb",
  });
  assert.equal(viewerImage({ ...photo, availability: "missing", thumbnailUrl: null }, new Set()), null);
});

test("virtual panning stays within zoomed image bounds and resets on fit", () => {
  const frame = { width: 800, height: 600 };
  const image = { width: 800, height: 400 };
  const offset = { x: 900, y: -300 };
  assert.deepEqual(viewerPan(offset, 2, frame, image), { x: 400, y: -100 });
  assert.deepEqual(viewerPan(offset, 1, frame, image), { x: 0, y: 0 });
});
