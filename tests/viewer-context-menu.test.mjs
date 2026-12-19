import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const browser = process.env.PHOTO_FINDER_TEST_CHROMIUM;
const playwrightModule = process.env.PHOTO_FINDER_TEST_PLAYWRIGHT;

// Bundled into a local page so the test runs the real component and styles without Tauri.
function mountViewer({ createRoot, createElement, flushSync, PhotoViewer }) {
  const root = createRoot(document.querySelector("main"));
  const image = "data:image/svg+xml," + encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><rect width="800" height="800" fill="teal"/></svg>',
  );
  const photos = ["Photo synthétique A", "Photo synthétique B"].map((title, index) => ({
    id: String(index), title, availability: "available", previewUrl: image,
  }));
  function render(index) {
    flushSync(() => root.render(createElement(PhotoViewer, {
      photo: photos[index],
      index,
      count: photos.length,
      onStep: (delta) => render(Math.max(0, Math.min(index + delta, photos.length - 1))),
      onClose: () => root.render(null),
    })));
  }
  window.renderViewerFixture = render;
  render(0);
}

test("VC-01 dans Chromium sans fenêtre", {
  skip: !playwrightModule && "Définir PHOTO_FINDER_TEST_PLAYWRIGHT",
  timeout: 45_000,
}, async () => {
  const { chromium } = await import(pathToFileURL(playwrightModule).href);
  const { build } = await import("vite");
  const entry = resolve(root, "tests/viewer-context-menu-fixture.ts");
  const [bundle] = await build({
    root,
    configFile: false,
    logLevel: "error",
    define: { "process.env.NODE_ENV": JSON.stringify("production") },
    plugins: [{
      name: "viewer-context-menu-fixture",
      resolveId: (id) => id === entry ? entry : null,
      load: (id) => id === entry ? `
        import { createElement } from 'react';
        import { createRoot } from 'react-dom/client';
        import { flushSync } from 'react-dom';
        import { PhotoViewer } from '../src/components/PhotoViewer';
        import '../src/index.css';
        const mount = ${mountViewer.toString()};
        mount({ createRoot, createElement, flushSync, PhotoViewer });
      ` : null,
    }],
    build: { write: false, lib: { entry, name: "ViewerContextMenuFixture", formats: ["iife"] } },
  });
  const script = bundle.output.find(part => part.type === "chunk").code;
  const style = bundle.output.find(part => part.fileName.endsWith(".css")).source;
  const target = resolve(root, "target");
  await mkdir(target, { recursive: true });
  const profile = await mkdtemp(resolve(target, "u11.2-chromium-"));
  let context;
  try {
    context = await chromium.launchPersistentContext(profile, {
      executablePath: browser,
      headless: true,
      viewport: { width: 520, height: 540 },
      args: ["--disable-gpu"],
      timeout: 20_000,
    });
    const [page] = context.pages();
    await page.setContent(`<!doctype html><meta charset="utf-8"><style>${style}</style><main></main>`);
    await page.addScriptTag({ content: script });
    const menu = page.getByRole("menu");
    const stage = page.getByRole("group", { name: "Photo active" });
    const dialog = page.getByRole("dialog");
    const image = page.getByRole("img", { name: "Photo synthétique A" });
    await image.evaluate(element => element.decode());
    const fullscreen = page.getByRole("button", { name: "Plein écran", exact: true });
    const isFocused = (locator) => locator.evaluate(element => element === document.activeElement);

    const frame = await stage.boundingBox();
    const background = { x: Math.ceil(frame.x) + 1, y: Math.round(frame.y + frame.height / 2) };
    assert.equal(await stage.evaluate((element, { x, y }) => document.elementFromPoint(x, y) === element, background), true);
    await page.mouse.click(background.x, background.y, { button: "right" });
    assert.equal(await menu.count(), 0, "Le fond de la zone image ne doit pas ouvrir le menu.");

    for (const mode of ["fenêtré", "plein écran"]) {
      if (mode === "plein écran") {
        await fullscreen.click();
        await page.waitForFunction(() => document.fullscreenElement?.classList.contains("viewer-screen"));
      }
      await stage.focus();
      await page.keyboard.press("+");
      await page.keyboard.press("+");
      await page.keyboard.press("Shift+ArrowRight");
      await page.keyboard.press("Shift+ArrowDown");
      const transform = await image.evaluate(element => element.style.transform);
      assert.match(transform, /^translate\(-\d+px, -\d+px\) scale\(2\)$/);
      const { points, width, height } = await image.evaluate(element => {
        const bounds = element.getBoundingClientRect();
        const frame = element.parentElement.getBoundingClientRect();
        const left = Math.ceil(Math.max(0, frame.left, bounds.left)) + 1;
        const top = Math.ceil(Math.max(0, frame.top, bounds.top)) + 1;
        const right = Math.floor(Math.min(innerWidth, frame.right, bounds.right)) - 1;
        const bottom = Math.floor(Math.min(innerHeight, frame.bottom, bounds.bottom)) - 1;
        return {
          points: [[left, top], [right, top], [left, bottom], [right, bottom],
            [Math.round((left + right) / 2), Math.round((top + bottom) / 2)]],
          width: innerWidth,
          height: innerHeight,
        };
      });

      for (const [x, y] of points) {
        assert.equal(await image.evaluate((element, [x, y]) => document.elementFromPoint(x, y) === element, [x, y]), true,
          `${mode} (${x}, ${y}) doit atteindre l’image`);
        await page.mouse.click(x, y, { button: "right" });
        await menu.waitFor();
        const box = await menu.boundingBox();
        assert.ok(box.x >= 8 && box.y >= 8 && box.x + box.width <= width - 8 && box.y + box.height <= height - 8,
          `${mode} (${x}, ${y}) doit laisser le menu entièrement visible`);
        assert.ok(Math.abs(box.x - Math.max(8, Math.min(x, width - box.width - 8))) < 1 &&
          Math.abs(box.y - Math.max(8, Math.min(y, height - box.height - 8))) < 1,
        `${mode} (${x}, ${y}) doit ancrer le menu au pointeur dans les limites de la fenêtre`);
        await page.mouse.click(2, 2);
        await menu.waitFor({ state: "hidden" });
        assert.equal(await isFocused(stage), true);
        assert.equal(await image.evaluate(element => element.style.transform), transform);
      }
      await page.keyboard.press("Shift+F10");
      await menu.waitFor();
      await page.keyboard.press("Escape");
      await menu.waitFor({ state: "hidden" });
      assert.equal(await isFocused(stage), true);
      assert.equal(await image.evaluate(element => element.style.transform), transform);
      if (mode === "fenêtré") await page.keyboard.press("0");
      else assert.equal(await page.evaluate(() => document.fullscreenElement?.classList.contains("viewer-screen")), true);
    }

    await fullscreen.click();
    await page.waitForFunction(() => !document.fullscreenElement);
    await stage.focus();

    const transform = await image.evaluate(element => element.style.transform);
    await page.keyboard.press("ContextMenu");
    await menu.waitFor();
    assert.equal(await stage.getAttribute("aria-expanded"), "true");
    const items = menu.getByRole("menuitem");
    assert.deepEqual(await items.allTextContents(), [
      "☆ Ajouter aux favoris", "Ajouter à un album", "Identifier une personne", "Identifier un objet",
    ]);
    assert.equal(await menu.getByRole("menuitem", { disabled: true }).count(), 4);
    assert.equal(await isFocused(items.first()), true);
    for (const [key, index] of [["ArrowUp", 3], ["ArrowDown", 0], ["End", 3], ["Home", 0]]) {
      await page.keyboard.press(key);
      assert.equal(await isFocused(items.nth(index)), true, key);
    }
    for (const key of ["ArrowRight", "ArrowLeft", "+", "0", "Enter", "Space"]) await page.keyboard.press(key);
    assert.equal(await image.evaluate(element => element.style.transform), transform);

    const menuBox = await menu.boundingBox();
    await page.mouse.click(menuBox.x + 2, menuBox.y + 2);
    assert.equal(await isFocused(items.first()), true);
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await dialog.isVisible(), true);
    assert.equal(await isFocused(stage), true);
    assert.equal(await image.evaluate(element => element.style.transform), transform);

    await page.keyboard.press("Shift+F10");
    await menu.waitFor();
    await page.keyboard.press("Tab");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await isFocused(page.getByRole("button", { name: "Suivante" })), true);

    await stage.focus();
    await page.keyboard.press("ContextMenu");
    await menu.waitFor();
    await page.evaluate(() => window.renderViewerFixture(1));
    await menu.waitFor({ state: "hidden" });
    await page.getByRole("img", { name: "Photo synthétique B" }).waitFor();
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "hidden" });
  } finally {
    await context?.close();
    await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
});
