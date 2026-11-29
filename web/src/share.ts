import { trackShare, type ShareKind } from './analytics';
import { loadCatalog, type Cover, type ImportedEffect } from './catalog';
import { PREVIEW_TARGET } from './generated/site';
import { readCover, withDetails } from './import/library';
import { restoreImports } from './import/lut';
import { effectCode, effectId, isNativeLookId, NATIVE_LOOK_IDS } from './import/names';
import { loadImports, saveImport } from './import/store';
import { loadWasm } from './package';
import { holdsRecipe, LIBRARY_MAX, loadLibrary, saveLibrary, withIds, withPreset, type Recipe } from './recipes';
import { loadSelection, resolveSelection, saveSelection, selectImport } from './selection';

// The share links of the app open on the site: `grkit.app/recipe#<payload>` and
// `grkit.app/filmlook#<payload>` (`grkit_core::share`). The page shows what a link holds and
// adds it to the libraries of this browser.

/** An imported Look that a link holds: its effect file, rebuilt byte for byte, and its cover. */
export interface SharedLook {
  id: string;
  name: string;
  monochrome: boolean;
  cover: Cover;
  grf: Uint8Array;
}

/** What a share link holds. */
export type Shared =
  | {
      kind: 'recipe';
      recipe: Recipe;
      /** The ID of the GRKit Look of the recipe, or null for a native look or Film Look Off. */
      lookId: string | null;
      /** The Look itself, for an imported Look only. */
      look: SharedLook | null;
    }
  | { kind: 'filmlook'; look: SharedLook };

/**
 * What the page shows for the fragment of its address: no payload (the short-link service sends
 * removed and unknown links without one), a link of a newer GRKit, a link that it cannot read,
 * or what the link holds.
 */
export type ShareState =
  | { status: 'missing' }
  | { status: 'update' }
  | { status: 'invalid' }
  | { status: 'ready'; payload: string; shared: Shared };

type Wasm = Awaited<ReturnType<typeof loadWasm>>;
type Codec = Pick<Wasm, 'decodeShare' | 'shareNeedsUpdate'>;

function sharedLook(value: unknown, grf: Uint8Array): SharedLook | null {
  const look = value as Partial<Record<keyof SharedLook, unknown>> | null;
  const cover = readCover(look?.cover);
  if (!look || typeof look.id !== 'string' || typeof look.name !== 'string' || !cover || grf.length === 0) {
    return null;
  }
  return { id: look.id, name: look.name, monochrome: look.monochrome === true, cover, grf };
}

/** The state of the share page at the fragment `hash` (with or without `#`). */
export function readShare(hash: string, codec: Codec): ShareState {
  const payload = hash.replace(/^#/, '');
  if (payload === '') return { status: 'missing' };
  if (codec.shareNeedsUpdate(payload)) return { status: 'update' };
  let link;
  try {
    link = codec.decodeShare(payload);
  } catch {
    return { status: 'invalid' };
  }
  try {
    const summary = JSON.parse(link.summary()) as { kind?: unknown; recipe?: Recipe; lookId?: unknown; look?: unknown };
    const grf = link.look();
    if (summary.kind === 'filmlook') {
      const look = sharedLook(summary.look, grf);
      return look ? { status: 'ready', payload, shared: { kind: 'filmlook', look } } : { status: 'invalid' };
    }
    if (summary.kind !== 'recipe' || !summary.recipe) return { status: 'invalid' };
    const look = summary.look ? sharedLook(summary.look, grf) : null;
    if (summary.look && !look) return { status: 'invalid' };
    const lookId = typeof summary.lookId === 'string' ? summary.lookId : null;
    return { status: 'ready', payload, shared: { kind: 'recipe', recipe: summary.recipe, lookId, look } };
  } catch {
    return { status: 'invalid' };
  } finally {
    link.free();
  }
}

const states = new Map<string, Promise<ShareState>>();

/**
 * One decode for each fragment, so `use()` gets the same promise on each render. A link that the
 * page can show counts as opened, with its kind only.
 */
export function openShare(hash: string): Promise<ShareState> {
  let state = states.get(hash);
  if (!state) {
    state = loadWasm().then((wasm) => {
      const read = readShare(hash, wasm);
      if (read.status === 'ready') trackShare('share_opened', read.shared.kind);
      return read;
    });
    states.set(hash, state);
    state.catch(() => states.delete(hash));
  }
  return state;
}

/** The link of the GRKit app for the same payload. */
export const appLink = (kind: ShareKind, payload: string) => `grkit://${kind}#${payload}`;

/**
 * Where the Look of a recipe comes from: `imported` (in the link), `firmware` (unlocked from a
 * Ricoh firmware; the link holds its ID only), `builtin` (the catalog of the site), or `none`
 * (a native look, or Film Look Off).
 */
export type LookSource = 'imported' | 'firmware' | 'builtin' | 'none';

export function lookSource(shared: Shared): LookSource {
  if (shared.kind === 'filmlook' || shared.look) return 'imported';
  if (!shared.lookId) return 'none';
  return isNativeLookId(shared.lookId) ? 'firmware' : 'builtin';
}

/** An effect that this browser has: its ID and its effect file. */
export interface KnownLook {
  id: string;
  blob: Uint8Array;
}

/**
 * What adding the shared Look needs: nothing when the browser has the same Look (`have`), the
 * Look as it is (`add`), or the Look under the new ID `id` (`rename`). A new ID is the next free
 * ID of `effectId`: the browser has a Look with the shared ID and other content, or another
 * Look has the code of the shared ID, so a recipe of one Look would apply the other.
 */
export type LookPlan = { action: 'have' } | { action: 'add' } | { action: 'rename'; id: string };

export function planLook(look: KnownLook, imports: readonly KnownLook[], catalog: readonly string[]): LookPlan {
  const same = imports.find((item) => item.id === look.id);
  if (same && sameBytes(same.blob, look.blob)) return { action: 'have' };
  const taken = [...catalog, ...imports.map((item) => item.id)];
  const code = effectCode(look.id);
  const clash = same || [...taken, ...NATIVE_LOOK_IDS].some((id) => id !== look.id && effectCode(id) === code);
  if (!clash) return { action: 'add' };
  return { action: 'rename', id: effectId(look.id.replace(/^lut-/, ''), new Set(taken)) };
}

function sameBytes(a: Uint8Array, b: Uint8Array): boolean {
  return a.length === b.length && a.every((byte, index) => byte === b[index]);
}

/** A recipe of a link in the library of its camera line: added, already there, or no room. */
export type RecipeAdd = { result: 'added'; library: Recipe[] } | { result: 'held' } | { result: 'full' };

export function addRecipe(library: readonly Recipe[], recipe: Recipe): RecipeAdd {
  if (holdsRecipe(library, recipe)) return { result: 'held' };
  if (library.length >= LIBRARY_MAX) return { result: 'full' };
  return { result: 'added', library: withIds(withPreset(library, recipe)) };
}

/** What the page and this browser give `addShared`. Tests give their own. */
export interface ShareStore {
  storage: Storage | null;
  /** The imports of this browser (`loadImports`). */
  imports: () => Promise<readonly ImportedEffect[]>;
  /** The IDs of the effects of the catalog. */
  catalog: () => Promise<readonly string[]>;
  /** Keeps a shared Look among the imports of this browser. */
  saveLook: (grf: Uint8Array, cover: Cover) => Promise<void>;
  /** The Look under another ID, and the recipe with its code (`renameSharedLook`). */
  rename: (look: SharedLook, recipe: Recipe | null, id: string) => Promise<{ grf: Uint8Array; recipe: Recipe | null }>;
}

/** What `addShared` did. */
export interface ShareAdded {
  /** The recipe: added, already in the library, or no room. Absent for a Film Look link. */
  recipe?: RecipeAdd['result'];
  /** The imported Look: already there, added, or added under the ID `lookId`. */
  look?: 'have' | 'added' | 'renamed';
  /** The ID of the Look of the link in this browser. */
  lookId?: string;
  /** The firmware Look of a recipe needs its unlock first. */
  unlock?: boolean;
  /** The package has no room to check the Look. */
  selectionFull?: boolean;
}

/**
 * Adds what a link holds to the libraries of this browser: the imported Look first, under a new
 * ID when `planLook` says so, then the recipe to the library of its camera line. The Look of the
 * recipe joins the checked film looks, so the next install from the site puts it on the camera.
 */
export async function addShared(shared: Shared, store: ShareStore): Promise<ShareAdded> {
  const [imports, catalog] = await Promise.all([store.imports(), store.catalog()]);
  const added: ShareAdded = {};
  let recipe = shared.kind === 'recipe' ? shared.recipe : null;
  let lookId = shared.kind === 'recipe' ? shared.lookId : shared.look.id;
  const look = shared.look;
  if (look) {
    const plan = planLook(
      { id: look.id, blob: look.grf },
      imports.map((effect) => ({ id: effect.id, blob: effect.imported.blob })),
      catalog,
    );
    if (plan.action === 'have') added.look = 'have';
    else if (plan.action === 'add') {
      await store.saveLook(look.grf, look.cover);
      added.look = 'added';
    } else {
      const renamed = await store.rename(look, recipe, plan.id);
      await store.saveLook(renamed.grf, look.cover);
      recipe = renamed.recipe;
      lookId = plan.id;
      added.look = 'renamed';
    }
    added.lookId = lookId ?? undefined;
  }
  const owned = [...imports.map((effect) => effect.id), ...(lookId ? [lookId] : [])];
  if (lookId && isNativeLookId(lookId) && !imports.some((effect) => effect.id === lookId)) {
    added.unlock = true;
  } else if (lookId && (catalog.includes(lookId) || owned.includes(lookId))) {
    const checked = resolveSelection(loadSelection(store.storage), catalog, owned);
    const { selection, full } = selectImport(checked, [lookId], 'exact');
    if (selection !== checked) saveSelection(store.storage, selection);
    if (full) added.selectionFull = true;
  }
  if (recipe) {
    const result = addRecipe(loadLibrary(store.storage, recipe.family), recipe);
    if (result.result === 'added') saveLibrary(store.storage, recipe.family, result.library);
    added.recipe = result.result;
  }
  return added;
}

function browserStorage(): Storage | null {
  try {
    return localStorage;
  } catch {
    return null;
  }
}

const restored = new WeakMap<Uint8Array, Promise<ImportedEffect>>();

/**
 * The shared Look as an import of the page, with its preview table: the restore of an effect
 * file of a package (`restoreImports`), with the cover of the link. One restore for each file.
 */
export function sharedEffect(grf: Uint8Array, cover: Cover): Promise<ImportedEffect> {
  let effect = restored.get(grf);
  if (!effect) {
    effect = (async () => {
      const catalog = await loadCatalog(PREVIEW_TARGET);
      if (!catalog.baseGamma) throw new Error('The catalog has no base gamma');
      const { effects } = await restoreImports([{ bytes: grf }], 'GRKit link', catalog.baseGamma, [], new AbortController().signal);
      const [first] = effects;
      if (!first) throw new Error('The shared Look cannot be read');
      return withDetails(first, { cover });
    })();
    restored.set(grf, effect);
    effect.catch(() => restored.delete(grf));
  }
  return effect;
}

/** The store of this browser: its storage, its imports, and the catalog of the site. */
export function browserShareStore(): ShareStore {
  return {
    storage: browserStorage(),
    imports: loadImports,
    catalog: async () => (await loadCatalog(PREVIEW_TARGET)).effects.map((effect) => effect.id),
    saveLook: async (grf, cover) => saveImport(await sharedEffect(grf, cover)),
    async rename(look, recipe, id) {
      const wasm = await loadWasm();
      const renamed = wasm.renameSharedLook(look.grf, JSON.stringify(look.cover), recipe ? JSON.stringify(recipe) : '', id);
      try {
        const text = renamed.recipe();
        return { grf: renamed.grf(), recipe: text ? (JSON.parse(text) as Recipe) : null };
      } finally {
        renamed.free();
      }
    },
  };
}
