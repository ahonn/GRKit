import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { beforeAll, describe, expect, it } from 'vitest';
import type { ImportedEffect } from './catalog';
import { effectCode } from './import/names';
import { loadLibrary } from './recipes';
import { loadSelection } from './selection';
import {
  addShared,
  appLink,
  lookSource,
  planLook,
  readShare,
  type Shared,
  type ShareState,
  type ShareStore,
} from './share';

/** A GR III recipe "Bennet 800" with a native color look and no GRKit Look. */
const GOLDEN = 'AQEBBQAAKJd-kR4AgTOW1ASQBAAAAAAAAApCZW5uZXQgODAw';
const LINKS = JSON.parse(readFileSync(resolve(import.meta.dirname, 'test/fixtures/share-links.json'), 'utf8')) as Record<
  'filmlook' | 'builtin' | 'imported' | 'firmware' | 'newer',
  string
>;

type Wasm = typeof import('./wasm/grkit_wasm.js');
let wasm: Wasm;

beforeAll(async () => {
  // The checks read the build of `pnpm wasm`.
  wasm = await import('./wasm/grkit_wasm.js');
  await wasm.default({ module_or_path: readFileSync(resolve(import.meta.dirname, 'wasm/grkit_wasm_bg.wasm')) });
});

function ready(state: ShareState): Shared {
  if (state.status !== 'ready') throw new Error(`Expected a link, got ${state.status}`);
  return state.shared;
}

describe('readShare', () => {
  it('shows a removed link for an address without a payload', () => {
    expect(readShare('', wasm)).toEqual({ status: 'missing' });
    expect(readShare('#', wasm)).toEqual({ status: 'missing' });
  });

  it('tells a link of a newer GRKit apart from a damaged one', () => {
    expect(readShare(`#${LINKS.newer}`, wasm)).toEqual({ status: 'update' });
    expect(readShare('#not+a+link', wasm)).toEqual({ status: 'invalid' });
    expect(readShare(`#${GOLDEN.slice(0, -3)}`, wasm)).toEqual({ status: 'invalid' });
  });

  it('reads a recipe with a native look', () => {
    const state = readShare(`#${GOLDEN}`, wasm);
    expect(state).toMatchObject({ status: 'ready', payload: GOLDEN });
    const shared = ready(state);
    expect(shared).toMatchObject({ kind: 'recipe', lookId: null, look: null });
    if (shared.kind !== 'recipe') return;
    expect(shared.recipe).toMatchObject({ name: 'Bennet 800', family: 'gr3', look: { kind: 'native' } });
    expect(lookSource(shared)).toBe('none');
    expect(appLink('recipe', GOLDEN)).toBe(`grkit://recipe#${GOLDEN}`);
  });

  it('tells each Look of a recipe apart', () => {
    expect(lookSource(ready(readShare(LINKS.builtin, wasm)))).toBe('builtin');
    expect(lookSource(ready(readShare(LINKS.firmware, wasm)))).toBe('firmware');
    const imported = ready(readShare(LINKS.imported, wasm));
    expect(lookSource(imported)).toBe('imported');
    expect(imported.look).toMatchObject({ id: 'lut-shared-look', name: 'Shared Look', cover: { brand: 'GRKit' } });
  });

  it('reads a Film Look with its effect file', () => {
    const shared = ready(readShare(LINKS.filmlook, wasm));
    expect(shared.kind).toBe('filmlook');
    expect(shared.look?.grf.length).toBe(8704);
  });
});

describe('planLook', () => {
  const look = { id: 'lut-shared-look', blob: new Uint8Array([1, 2, 3]) };

  it('adds a new Look, and keeps the one that the browser has', () => {
    expect(planLook(look, [], ['vision3-500t-supra-v1'])).toEqual({ action: 'add' });
    expect(planLook(look, [{ ...look, blob: new Uint8Array([1, 2, 3]) }], [])).toEqual({ action: 'have' });
  });

  it('gives the next free ID to a Look whose ID the browser has with other content', () => {
    const taken = [{ id: 'lut-shared-look', blob: new Uint8Array([9]) }];
    expect(planLook(look, taken, [])).toEqual({ action: 'rename', id: 'lut-shared-look-2' });
    expect(planLook(look, [...taken, { id: 'lut-shared-look-2', blob: new Uint8Array() }], [])).toEqual({
      action: 'rename',
      id: 'lut-shared-look-3',
    });
  });

  it('gives a new ID to a Look whose code another Look has', () => {
    // Two IDs with one 15-bit code.
    const code = effectCode(look.id);
    let other = '';
    for (let n = 0; !other; n += 1) if (effectCode(`lut-x${n}`) === code) other = `lut-x${n}`;
    const plan = planLook(look, [{ id: other, blob: new Uint8Array() }], []);
    expect(plan.action).toBe('rename');
    if (plan.action === 'rename') expect(effectCode(plan.id)).not.toBe(code);
  });
});

/** A storage of one test. */
function memoryStorage(): Storage {
  const items = new Map<string, string>();
  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => void items.set(key, value),
    removeItem: (key) => void items.delete(key),
    clear: () => items.clear(),
    key: (index) => [...items.keys()][index] ?? null,
    get length() {
      return items.size;
    },
  };
}

/** A browser with the imports `imports`, the catalog `catalog`, and the wasm rename. */
function store(imports: { id: string; blob: Uint8Array }[], catalog: string[] = []) {
  const saved: Uint8Array[] = [];
  const browser: ShareStore = {
    storage: memoryStorage(),
    imports: async () => imports.map((item) => ({ id: item.id, imported: { blob: item.blob } }) as ImportedEffect),
    catalog: async () => catalog,
    saveLook: async (grf) => void saved.push(grf),
    async rename(look, recipe, id) {
      const renamed = wasm.renameSharedLook(look.grf, JSON.stringify(look.cover), recipe ? JSON.stringify(recipe) : '', id);
      return { grf: renamed.grf(), recipe: renamed.recipe() ? JSON.parse(renamed.recipe()) : null };
    },
  };
  return { browser, saved };
}

describe('addShared', () => {
  it('adds a recipe once to the library of its camera line', async () => {
    const { browser } = store([]);
    const shared = ready(readShare(GOLDEN, wasm));
    expect(await addShared(shared, browser)).toEqual({ recipe: 'added' });
    expect(await addShared(shared, browser)).toEqual({ recipe: 'held' });
    expect(loadLibrary(browser.storage, 'gr3').map((recipe) => recipe.name)).toEqual(['Bennet 800']);
    expect(loadLibrary(browser.storage, 'gr4')).toEqual([]);
  });

  it('adds the imported Look first, under a new ID when the browser has its ID', async () => {
    const { browser, saved } = store([{ id: 'lut-shared-look', blob: new Uint8Array([9]) }]);
    const added = await addShared(ready(readShare(LINKS.imported, wasm)), browser);
    expect(added).toMatchObject({ look: 'renamed', lookId: 'lut-shared-look-2', recipe: 'added' });
    expect(saved).toHaveLength(1);
    expect(wasm.effectLabel(saved[0]!).id).toBe('lut-shared-look-2');
    const [recipe] = loadLibrary(browser.storage, 'gr3');
    expect(recipe?.look).toMatchObject({ kind: 'effect', code: effectCode('lut-shared-look-2') });
    expect(loadSelection(browser.storage)).toContain('lut-shared-look-2');
  });

  it('keeps a Look that the browser has, and checks a built-in Look', async () => {
    const shared = ready(readShare(LINKS.filmlook, wasm));
    const { browser, saved } = store([{ id: 'lut-shared-look', blob: shared.look!.grf.slice() }]);
    expect(await addShared(shared, browser)).toMatchObject({ look: 'have' });
    expect(saved).toHaveLength(0);

    const catalog = store([], ['vision3-500t-supra-v1', 'other']);
    catalog.browser.storage!.setItem('grkit.selection', '["other"]');
    await addShared(ready(readShare(LINKS.builtin, wasm)), catalog.browser);
    expect(catalog.saved).toHaveLength(0);
    expect(loadSelection(catalog.browser.storage)).toContain('vision3-500t-supra-v1');
  });

  it('adds a recipe with a firmware Look and asks for its unlock', async () => {
    const { browser } = store([]);
    expect(await addShared(ready(readShare(LINKS.firmware, wasm)), browser)).toEqual({ recipe: 'added', unlock: true });
    expect(loadSelection(browser.storage)).toBeNull();
  });
});
