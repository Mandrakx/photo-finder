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
  const image = (color) => "data:image/svg+xml," + encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><rect width="800" height="800" fill="${color}"/></svg>`,
  );
  const photos = ["Photo synthétique A", "Photo synthétique B"].map((title, index) => ({
    id: String(index), title, availability: "available", previewUrl: image(index === 0 ? "teal" : "steelblue"),
  }));
  const faceDetection = {
    read: async () => ({
      file_id: "synthetic", revision: 1, prior_masks: [], prior_confirmations: [],
      faces: [{ face_id: "synthetic-face", x: 0.3, y: 0.3, width: 0.2, height: 0.2, confirmed_person: null }],
    }),
  };
  function render(index) {
    flushSync(() => root.render(createElement(PhotoViewer, {
      photo: photos[index],
      index,
      count: photos.length,
      faceDetection,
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
    const layout = page.locator(".viewer-layout");
    const isFocused = (locator) => locator.evaluate(element => element === document.activeElement);
    const sendKeyboardContextMenu = (target) => target.evaluate(element => {
      const event = new MouseEvent("contextmenu", { bubbles: true, cancelable: true });
      // Reproduit la valeur exposée par Chromium pour un contextmenu issu du clavier.
      Object.defineProperty(event, "button", { value: -1 });
      return !element.dispatchEvent(event);
    });
    const photoState = () => image.evaluate(element => ({
      source: element.currentSrc,
      transform: getComputedStyle(element).transform,
      rect: element.getBoundingClientRect().toJSON(),
      viewport: [innerWidth, innerHeight],
      fullscreen: document.fullscreenElement?.classList.contains("viewer-screen") ?? false,
    }));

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
      const before = await photoState();
      const next = page.getByRole("button", { name: "Suivante" });
      for (const type of ["click", "contextmenu"]) {
        await page.keyboard.press("Shift+F10");
        await menu.waitFor();
        // Simule un clic remis directement à un contrôle derrière le menu.
        const handled = await next.evaluate((element, type) => {
          const button = type === "click" ? 0 : 2;
          const options = { bubbles: true, cancelable: true, button };
          return [
            !element.dispatchEvent(new PointerEvent("pointerdown", options)),
            !element.dispatchEvent(new MouseEvent(type, options)),
          ];
        }, type);
        assert.deepEqual(handled, [true, true], `${mode} : ${type} extérieur doit être consommé`);
        await menu.waitFor({ state: "hidden" });
        assert.equal(await isFocused(stage), true);
        assert.deepEqual(await photoState(), before, `${mode} : ${type} extérieur conserve le cadrage`);
      }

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
        assert.deepEqual(await photoState(), before, `${mode} : le clic extérieur conserve le cadrage`);
      }

      // Rejoue un clic central remis à un conteneur plutôt qu’à l’image.
      const [x, y] = points.at(-1);
      for (const target of [stage, layout]) {
        const handled = await target.evaluate((element, [clientX, clientY]) => !element.dispatchEvent(
          new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX, clientY }),
        ), [x, y]);
        assert.equal(handled, true, `${mode} : le conteneur doit traiter le clic central sur la photo`);
        await menu.waitFor();
        await page.keyboard.press("Escape");
        await menu.waitFor({ state: "hidden" });
        assert.equal(await isFocused(stage), true);
        assert.deepEqual(await photoState(), before, `${mode} : Échap conserve le cadrage`);
      }

      const handledOutside = await layout.evaluate(element => !element.dispatchEvent(
        new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: 2, clientY: 2 }),
      ));
      assert.equal(handledOutside, false, `${mode} : le conteneur doit laisser passer le clic hors photo`);
      assert.equal(await menu.count(), 0);

      await next.focus();
      for (const target of [layout, image]) {
        assert.equal(await sendKeyboardContextMenu(target), false, `${mode} : le raccourci hors photo reste disponible`);
      }
      assert.equal(await menu.count(), 0);
      for (const target of [layout, image]) {
        await stage.focus();
        assert.equal(await sendKeyboardContextMenu(target), true, `${mode} : le raccourci est relayé à la photo active`);
        await menu.waitFor();
        assert.equal(await isFocused(menu.getByRole("menuitem").first()), true);
        await page.keyboard.press("Escape");
        await menu.waitFor({ state: "hidden" });
        assert.equal(await isFocused(stage), true);
        assert.deepEqual(await photoState(), before, `${mode} : le raccourci relayé conserve le cadrage`);
      }

      // Laisser Chromium traduire le raccourci en contextmenu sans livrer le keydown à React.
      for (const shortcut of ["ContextMenu", "Shift+F10"]) {
        await stage.focus();
        await page.evaluate(() => {
          function skipShortcut(event) {
            if (event.key !== "ContextMenu" && !(event.key === "F10" && event.shiftKey)) return;
            event.stopPropagation();
            document.removeEventListener("keydown", skipShortcut, true);
          }
          document.addEventListener("keydown", skipShortcut, true);
        });
        await page.keyboard.press(shortcut);
        assert.equal(await menu.isVisible(), true, `${mode} : contextmenu natif après ${shortcut}`);
        assert.equal(await isFocused(menu.getByRole("menuitem").first()), true);
        const box = await menu.boundingBox();
        const [left, top] = points[0];
        assert.ok(Math.abs(box.x - Math.max(8, Math.min(left - 1, width - box.width - 8))) < 2 &&
          Math.abs(box.y - Math.max(8, Math.min(top - 1, height - box.height - 8))) < 2,
          `${mode} : ${shortcut} ancre le menu au coin visible de la photo`);
        await page.keyboard.press("Escape");
        await menu.waitFor({ state: "hidden" });
        assert.equal(await isFocused(stage), true);
        assert.deepEqual(await photoState(), before, `${mode} : ${shortcut} puis Échap conserve le cadrage`);
      }

      await page.keyboard.press("Shift+F10");
      await menu.waitFor();
      await page.keyboard.down("Escape");
      try {
        await menu.waitFor({ state: "hidden" });
        assert.equal(await isFocused(stage), true);
        assert.deepEqual(await photoState(), before, `${mode} : Maj+F10 puis Échap conserve le cadrage`);
        await page.keyboard.down("Escape");
        assert.equal(await dialog.isVisible(), true, `${mode} : maintenir Échap ne ferme que le menu`);
        assert.deepEqual(await photoState(), before, `${mode} : la répétition d’Échap conserve le cadrage`);
        // Le dialogue peut aussi recevoir une demande d’annulation pendant le même appui.
        await dialog.evaluate(element => element.requestClose());
        assert.equal(await dialog.isVisible(), true, `${mode} : l’annulation du même appui ne ferme que le menu`);
        assert.deepEqual(await photoState(), before, `${mode} : l’annulation du même appui conserve le cadrage`);
      } finally {
        await page.keyboard.up("Escape");
      }

      await page.keyboard.press("ContextMenu");
      await menu.waitFor();
      // Rejoue une remise du clavier à la zone photo après une perte de focus du menu.
      await stage.focus();
      await page.keyboard.press("0");
      assert.deepEqual(await photoState(), before, `${mode} : le menu ouvert intercepte la réinitialisation du zoom`);
      await page.keyboard.press("ArrowRight");
      assert.equal(await image.isVisible(), true, `${mode} : le menu ouvert intercepte le changement de photo`);
      await page.keyboard.press("Escape");
      await menu.waitFor({ state: "hidden" });
      assert.equal(await dialog.isVisible(), true);
      assert.equal(await isFocused(stage), true);
      assert.deepEqual(await photoState(), before, `${mode} : Échap ferme le menu malgré le changement de focus`);
      if (mode === "fenêtré") await page.keyboard.press("0");
      else assert.equal(await page.evaluate(() => document.fullscreenElement?.classList.contains("viewer-screen")), true);
    }

    await fullscreen.click();
    await page.waitForFunction(() => !document.fullscreenElement);
    await stage.focus();

    const transform = await image.evaluate(element => element.style.transform);
    await page.keyboard.press("Shift+F10");
    await menu.waitFor();
    // L’hôte peut demander l’annulation du dialogue sans livrer de keydown au menu.
    await dialog.evaluate(element => element.requestClose());
    assert.equal(await dialog.isVisible(), true);
    await menu.waitFor({ state: "hidden" });
    assert.equal(await isFocused(stage), true);
    assert.equal(await image.evaluate(element => element.style.transform), transform);

    await fullscreen.click();
    await page.waitForFunction(() => document.fullscreenElement?.classList.contains("viewer-screen"));
    await stage.focus();
    await page.keyboard.press("Shift+F10");
    await menu.waitFor();
    // Une sortie gérée par l’hôte peut se produire sans événement clavier dans la page.
    const beforeHostExit = await photoState();
    await page.evaluate(() => document.exitFullscreen());
    await page.setViewportSize({ width: 480, height: 500 });
    await menu.waitFor({ state: "hidden" });
    assert.equal(await dialog.isVisible(), true);
    assert.equal(await isFocused(stage), true);
    assert.equal(await image.evaluate(element => element.style.transform), transform);
    const afterHostExit = await photoState();
    assert.equal(beforeHostExit.fullscreen, true);
    assert.equal(afterHostExit.fullscreen, false);
    assert.equal(afterHostExit.source, beforeHostExit.source);
    assert.equal(afterHostExit.transform, beforeHostExit.transform);
    assert.notDeepEqual(afterHostExit.viewport, beforeHostExit.viewport);
    assert.notDeepEqual(afterHostExit.rect, beforeHostExit.rect);
    assert.equal(await page.getByRole("button", { name: /^Zoom 200 %/ }).isVisible(), true);
    await page.setViewportSize({ width: 520, height: 540 });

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

    const imageBox = await image.boundingBox();
    const stageBox = await stage.boundingBox();
    await page.mouse.click(
      Math.min(imageBox.x + imageBox.width, stageBox.x + stageBox.width) - 2,
      Math.min(imageBox.y + imageBox.height, stageBox.y + stageBox.height) - 2,
      { button: "right" },
    );
    await menu.waitFor();
    const regularBox = await menu.boundingBox();
    await page.evaluate(() => { document.documentElement.style.fontSize = "24px"; });
    await page.waitForFunction(({ width, height }) => {
      const bounds = document.querySelector('[role="menu"]').getBoundingClientRect();
      return bounds.width > width && bounds.height > height &&
        bounds.left >= 8 && bounds.top >= 8 && bounds.right <= innerWidth - 8 && bounds.bottom <= innerHeight - 8;
    }, regularBox, { timeout: 2_000 });
    await page.evaluate(() => { document.documentElement.style.fontSize = ""; });
    await page.setViewportSize({ width: 350, height: 360 });
    await page.waitForFunction(() => {
      const bounds = document.querySelector('[role="menu"]').getBoundingClientRect();
      return bounds.left >= 8 && bounds.top >= 8 && bounds.right <= innerWidth - 8 && bounds.bottom <= innerHeight - 8;
    });
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await image.evaluate(element => element.style.transform), transform);
    await page.setViewportSize({ width: 520, height: 540 });

    await page.setViewportSize({ width: 520, height: 140 });
    await stage.focus();
    await layout.evaluate(element => { element.scrollTop = 0; });
    assert.equal(await layout.evaluate(element => element.scrollHeight > element.clientHeight), true);
    const beforeShortMenu = await photoState();
    await page.keyboard.press("Shift+F10");
    await menu.waitFor();
    const shortBox = await menu.boundingBox();
    assert.ok(shortBox.y >= 8 && shortBox.y + shortBox.height <= 132);
    await page.keyboard.press("End");
    assert.equal(await isFocused(items.last()), true);
    assert.ok(await menu.evaluate(element => element.scrollTop > 0), "Le menu défile jusqu’à la dernière entrée.");
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await isFocused(stage), true);
    assert.deepEqual(await photoState(), beforeShortMenu);
    await page.setViewportSize({ width: 520, height: 540 });

    await page.getByRole("button", { name: "Visages", exact: true }).click();
    const face = page.getByRole("button", { name: "Visage 1", exact: true });
    await face.focus();
    const faceBox = await face.boundingBox();
    const faceStage = await stage.boundingBox();
    const viewport = page.viewportSize();
    const faceTransform = await image.evaluate(element => element.style.transform);
    await page.keyboard.press("Shift+F10");
    await menu.waitFor();
    assert.equal(await isFocused(items.first()), true);
    const anchoredMenu = await menu.boundingBox();
    const expectedX = Math.min(Math.max(8, faceStage.x, faceBox.x), viewport.width - anchoredMenu.width - 8);
    const expectedY = Math.min(Math.max(8, faceStage.y, faceBox.y), viewport.height - anchoredMenu.height - 8);
    assert.ok(Math.abs(anchoredMenu.x - expectedX) < 1 && Math.abs(anchoredMenu.y - expectedY) < 1,
      "Le menu ouvert au clavier doit partir du coin du cadre visible, dans les limites de la fenêtre.");
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await isFocused(face), true, "Échap doit rendre le focus au cadre invoqué au clavier.");
    assert.equal(await face.getAttribute("aria-pressed"), "false");

    assert.equal(await sendKeyboardContextMenu(layout), true, "Le conteneur doit relayer le raccourci du visage actif.");
    await menu.waitFor();
    assert.deepEqual(await menu.boundingBox(), anchoredMenu);
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await isFocused(face), true);

    await face.click({ button: "right" });
    await menu.waitFor();
    await page.mouse.click(2, 2);
    await menu.waitFor({ state: "hidden" });
    assert.equal(await isFocused(face), true, "Le clic extérieur doit rendre le focus au cadre invoqué à la souris.");
    assert.equal(await face.getAttribute("aria-pressed"), "false");
    assert.equal(await image.evaluate(element => element.style.transform), faceTransform);

    await stage.focus();
    await page.keyboard.press("ContextMenu");
    await menu.waitFor();
    await page.evaluate(() => window.renderViewerFixture(1));
    await menu.waitFor({ state: "hidden" });
    await page.getByRole("img", { name: "Photo synthétique B" }).waitFor();
    await stage.focus();
    await page.keyboard.press("ContextMenu");
    await menu.waitFor();
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    await dialog.evaluate(element => element.requestClose());
    await dialog.waitFor({ state: "hidden" });
  } finally {
    await context?.close();
    await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
});
