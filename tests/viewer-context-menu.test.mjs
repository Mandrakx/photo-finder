import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const browser = process.env.PHOTO_FINDER_TEST_CHROMIUM;
const playwrightModule = process.env.PHOTO_FINDER_TEST_PLAYWRIGHT;

// Bundled into a local page so the test runs the real component and styles without Tauri.
function exerciseViewer({ createRoot, createElement, flushSync, PhotoViewer }) {
  const root = createRoot(document.querySelector("main"));
  const image = "data:image/svg+xml," + encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><rect width="800" height="800" fill="teal"/></svg>',
  );
  const photos = ["Photo synthétique A", "Photo synthétique B"].map((title, index) => ({
    id: String(index), title, availability: "available", previewUrl: image,
  }));
  let photoIndex = 0;
  let closes = 0;
  let steps = 0;
  function render(index) {
    photoIndex = index;
    flushSync(() => root.render(createElement(PhotoViewer, {
      photo: photos[index],
      index,
      count: photos.length,
      onStep: () => { steps++; },
      onClose: () => { closes++; },
    })));
  }
  const find = (selector) => document.querySelector(selector);
  const menu = () => find('[role="menu"]');
  const labels = () => [...menu().querySelectorAll('[role="menuitem"]')].map(item => item.textContent.trim());
  const key = (target, key, options) => flushSync(() => target.dispatchEvent(
    new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...options }),
  ));
  const rightClick = (target, x, y) => flushSync(() => target.dispatchEvent(
    new MouseEvent("contextmenu", { button: 2, bubbles: true, cancelable: true, clientX: x, clientY: y }),
  ));
  function check(condition, message) {
    if (!condition) throw new Error(message);
  }

  render(0);
  const img = find(".viewer-stage img");
  return img.decode().then(() => {
    const stage = find(".viewer-stage");
    stage.focus();
    key(stage, "+");
    key(stage, "+");
    key(stage, "ArrowRight", { shiftKey: true });
    key(stage, "ArrowDown", { shiftKey: true });
    const transform = img.style.transform;
    check(transform !== "translate(0px, 0px) scale(1)" && !transform.startsWith("translate(0px, 0px)"),
      "Le scénario doit partir d’un zoom et d’un déplacement non nuls.");
    function checkSameView() {
      check(find("dialog").open && closes === 0 && steps === 0 && photoIndex === 0 &&
        find(".viewer-stage img") === img && img.style.transform === transform,
      "La photo, son zoom et son déplacement doivent rester identiques.");
    }

    check(rightClick(stage, 10, 10) && !menu(), "Le fond de la zone image ne doit pas ouvrir le menu.");
    const frame = stage.getBoundingClientRect();
    const bounds = img.getBoundingClientRect();
    for (const x of [Math.ceil(Math.max(frame.left, bounds.left)) + 1, Math.floor(Math.min(frame.right, bounds.right)) - 1]) {
      for (const y of [Math.ceil(Math.max(frame.top, bounds.top)) + 1, Math.floor(Math.min(frame.bottom, bounds.bottom)) - 1]) {
        const target = document.elementFromPoint(x, y);
        check(target === img, "Le bord testé doit appartenir à l’image visible.");
        check(!rightClick(target, x, y) && menu(), "Le clic droit doit ouvrir le menu applicatif.");
        const rect = menu().getBoundingClientRect();
        check(rect.left >= 8 && rect.top >= 8 && rect.right <= innerWidth - 8 && rect.bottom <= innerHeight - 8,
          "Le menu doit rester dans la fenêtre aux quatre bords.");
        check(Math.abs(rect.left - Math.max(8, Math.min(x, innerWidth - rect.width - 8))) < 1 &&
          Math.abs(rect.top - Math.max(8, Math.min(y, innerHeight - rect.height - 8))) < 1,
        "Le menu doit partir du pointeur et se décaler seulement pour tenir dans la fenêtre.");
        const outside = document.elementFromPoint(2, 2);
        check(outside === find(".viewer-context-layer"), "Le clic extérieur doit atteindre le fond du menu.");
        flushSync(() => outside.click());
        check(!menu(), "Le clic extérieur doit fermer le menu.");
        checkSameView();
      }
    }

    check(!key(stage, "ContextMenu") && menu(), "La touche Menu doit ouvrir les actions.");
    check(find(".viewer-stage").getAttribute("aria-expanded") === "true", "L’état ouvert doit être exposé.");
    check(JSON.stringify(labels()) === JSON.stringify([
      "☆ Ajouter aux favoris", "Ajouter à un album", "Identifier une personne", "Identifier un objet",
    ]), "Les quatre entrées doivent être présentes.");
    const items = menu().querySelectorAll('[role="menuitem"]');
    check([...items].every(item => item.getAttribute("aria-disabled") === "true"), "Les actions des lots suivants sont désactivées.");
    check(document.activeElement === items[0], "Le menu doit recevoir le focus.");
    key(items[0], "ArrowUp");
    check(document.activeElement === items[3], "Flèche haut doit boucler vers la dernière entrée.");
    key(items[3], "ArrowDown");
    check(document.activeElement === items[0], "Flèche bas doit boucler vers la première entrée.");
    key(items[0], "End");
    check(document.activeElement === items[3], "Fin doit atteindre la dernière entrée.");
    key(items[3], "Home");
    check(document.activeElement === items[0], "Début doit atteindre la première entrée.");
    for (const shortcut of ["ArrowRight", "ArrowLeft", "+", "0", "Enter", " "]) key(items[0], shortcut);
    checkSameView();
    check(!key(items[0], "Escape") && !menu() && document.activeElement === stage,
      "Échap doit fermer le menu et rétablir le focus sur la photo.");
    checkSameView();

    check(!key(stage, "F10", { shiftKey: true }) && menu(), "Maj+F10 doit rouvrir le menu.");
    key(document.activeElement, "Tab");
    check(!menu(), "Tab doit quitter le menu.");
    checkSameView();

    key(stage, "ContextMenu");
    check(menu(), "Le menu doit être ouvert avant de changer de photo.");
    render(1);
    check(!menu() && find("#viewer-title").textContent === photos[1].title,
      "Le changement de photo doit fermer le menu précédent.");
  });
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
        const run = ${exerciseViewer.toString()};
        window.viewerContextMenuResult = Promise.resolve()
          .then(() => run({ createRoot, createElement, flushSync, PhotoViewer }));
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
    await page.evaluate(async () => {
      if (!window.viewerContextMenuResult) throw new Error("Le scénario Chromium n’a pas démarré.");
      await window.viewerContextMenuResult;
    });
    const menu = page.getByRole("menu");
    const stage = page.getByRole("group", { name: "Photo active" });
    await page.getByRole("img", { name: "Photo synthétique B" }).click({ button: "right" });
    await menu.waitFor();
    await page.mouse.click(2, 2);
    await menu.waitFor({ state: "hidden" });
    assert.equal(await stage.evaluate(element => element === document.activeElement), true);

    await page.keyboard.press("Shift+F10");
    await menu.waitFor();
    await page.keyboard.press("Tab");
    await menu.waitFor({ state: "hidden" });
    assert.equal(await page.evaluate(() => document.activeElement.textContent), "Précédente");
    await page.keyboard.press("Escape");
    await page.getByRole("dialog").waitFor({ state: "hidden" });
  } finally {
    await context?.close();
    await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
});
