import { CATALOG_SCHEMA } from './generated/site';
import type { CoverColors, CoverTemplate } from './coverPalette';
import type { Input } from './import/names';
import { reloadOnce } from './reload';

export { MAX_EFFECTS } from './generated/site';

/** The fields of a film cover icon, as `effect.json` gives them (`crates/grkit-core/src/cover/`). */
export interface Cover {
  template: CoverTemplate;
  brand: string;
  name: string;
  /** Missing when the cover shows a large name instead of a number. */
  number?: string;
  /** A light band at the bottom of a film box (`box` only). */
  band?: boolean;
  /**
   * RGB fills for the cover. Older catalogs omit it; the page then uses packaging colors from the
   * film stock where it draws colors. Rust takes this object as-is — no named presets on the
   * compiler side.
   */
  colors?: CoverColors;
}

/** The fields that the page shows for each effect. */
interface EffectFields {
  id: string;
  name: string;
  /** The ADJ icon: 40 x 40 RGBA pixels, base64-encoded. */
  icon: string;
  /** The cover fields of the icon. Catalogs of releases before 1.0.1 do not have them. */
  cover?: Cover;
  monochrome: boolean;
}

/** One effect of `effects/<target>/catalog.json`, which `grkit effects publish` writes. */
export interface CatalogEffect extends EffectFields {
  look: string;
  origin: string;
  license: string;
  /** The `.GRF` filename, the same in the site and in the package. */
  file: string;
  sha256: string;
  /** The preview table path, relative to the catalog. */
  preview: string;
  imported?: undefined;
  card?: undefined;
}

/**
 * An effect that this page made in the browser: a fit of a LUT, or a native look of a firmware
 * file that the user chose. It has no site files.
 */
export interface ImportedEffect<I extends Imported = Imported> extends EffectFields {
  /**
   * Can be missing for an effect restored from a package without its details: the effect file
   * keeps only the icon pixels.
   */
  cover: I extends RestoredImport ? Cover | undefined : Cover;
  /** The key of the preview table in the preview cache (`provideTable`). */
  preview: string;
  imported: I;
  card?: undefined;
}

/**
 * An effect file on the connected card that the catalog and the imports do not have, such as an
 * import from an earlier visit. The page shows it without a preview.
 */
export interface CardEffect extends EffectFields {
  imported?: undefined;
  card: {
    /** The path of the file from the card root. */
    path: string;
    bytes: Uint8Array;
  };
}

/** An effect that a package can hold. */
export type PackageEffect = Effect | CardEffect;

/** `imported` tells the two kinds apart. */
export type Effect = CatalogEffect | ImportedEffect;

export const GRADES = ['A', 'B', 'C', 'D'] as const;
/** How closely an imported effect follows its LUT, from A (nearly the same) to D. */
export type Grade = (typeof GRADES)[number];

/** The data of an imported effect that the package and the preview use. */
interface ImportData {
  /** The compiled `.GRF` effect, which the package takes as it is. */
  blob: Uint8Array;
  /** The RAW preview table, in the format of the catalog tables. */
  table: Uint8Array;
}

/** What `importLut` returns for one LUT, besides the effect fields. */
export interface LutImport extends ImportData {
  kind: 'lut';
  grade: Grade;
  /** The input encoding that the fit used: the user's choice or the guess. */
  input: Input;
  /** Conditions to check before using the effect, in English, as grkit-wasm gives them. */
  warnings: readonly string[];
  /** The LUT file name. */
  source: string;
  /** JSON text of XMP preset hints, or empty when the source was a LUT or the hints are empty. */
  hints: string;
}

/**
 * A look that another camera has built in, which `nativeLooks` reads from the firmware file of
 * the user. Its data follows the Standard of GR III; `importsForCamera` tells which packages take it.
 */
export interface NativeImport extends ImportData {
  kind: 'native';
  /** The version of the firmware file, such as `1.20`. */
  version: string;
  /** The firmware file name. */
  source: string;
  /**
   * The tone curves of the preview (`NativeLookEffect.tone`), which redraw it without the
   * firmware file. A look unlocked before the page kept them has none.
   */
  tone?: Uint16Array;
}

/**
 * A LUT import that the page read back from a GRKit.zip, for a browser that lost its imports. The
 * file keeps the effect, its name, and its icon, but not the fit details of the import.
 */
export interface RestoredImport extends ImportData {
  kind: 'restored';
  /** The ZIP file name. */
  source: string;
}

/** `kind` tells the sources apart. */
export type Imported = LutImport | NativeImport | RestoredImport;

export interface Catalog {
  target: string;
  lutSize: number;
  baseline: string;
  /**
   * The Standard base gamma of the target's firmware, over which the page fits imported LUTs.
   * Catalogs before 1.1.0 do not have it, and the page then offers no import.
   */
  baseGamma?: Uint16Array;
  effects: readonly CatalogEffect[];
}

/** The `base_gamma` array of a catalog: 256 integers from 0 to 16384. */
export function readBaseGamma(value: unknown): Uint16Array | undefined {
  if (
    !Array.isArray(value) ||
    value.length !== 256 ||
    !value.every((item) => Number.isInteger(item) && item >= 0 && item <= 16384)
  ) {
    return undefined;
  }
  return Uint16Array.from(value as number[]);
}


export function siteUrl(path: string): string {
  // Site files sit under the root, also for a language page such as /ja/. The build renders the
  // page without a document and gives the root-relative address there.
  const root = `${import.meta.env.BASE_URL}${path}`;
  return typeof document === 'undefined' ? root : new URL(root, document.baseURI).href;
}

/**
 * The folder of the release data that this page was built with. The site keeps the data of each
 * recent release in a folder of its own (`.github/scripts/keep-release-data.sh`): the packager of a
 * release accepts only the runtimes of that release, and a browser can keep a page of an earlier
 * release open, or show it again from its cache, after a new release.
 */
const DATA_FOLDER = `v/${__GRKIT_VERSION__}/`;

/** A file of the release data of this page: a runtime, an effect, a module, a guide, or a signed statement. */
export function dataUrl(path: string): string {
  return siteUrl(`${DATA_FOLDER}${path}`);
}

/**
 * Whether `url` is a file of the release of this page: its release data or its own build files.
 * When the site has none of them, a newer release replaced this page.
 */
export function isReleaseFile(url: string): boolean {
  const path = new URL(url, 'https://grkit.app/').pathname;
  return path.startsWith(`/${DATA_FOLDER}`) || path.startsWith('/assets/');
}

export function effectUrl(target: string, path: string): string {
  return dataUrl(`effects/${target}/${path}`);
}

/** The preview table of `effect`: a catalog URL, or the cache key of an imported table. */
export function previewTable(target: string, effect: Effect): string {
  return effect.imported ? effect.preview : effectUrl(target, effect.preview);
}

async function fetchCatalog(target: string): Promise<Catalog> {
  const response = await fetch(effectUrl(target, 'catalog.json'), { cache: 'no-cache' });
  if (!response.ok) {
    // The site no longer keeps the release data of this page.
    if (response.status === 404) reloadOnce();
    throw new Error(`Catalog request failed: ${response.status}`);
  }
  const data = await response.json();
  if (
    data?.schema !== CATALOG_SCHEMA ||
    data.target !== target ||
    !Array.isArray(data.effects) ||
    data.preview?.input !== 'linear-srgb16' ||
    data.preview.shaper !== 'srgb' ||
    data.preview.order !== 'rgb' ||
    !Number.isInteger(data.preview.size) ||
    data.preview.size < 2 ||
    data.preview.size > 256 ||
    typeof data.preview.baseline !== 'string'
  ) {
    throw new Error('Unexpected catalog format');
  }
  return {
    target,
    lutSize: data.preview.size,
    baseline: data.preview.baseline,
    baseGamma: readBaseGamma(data.base_gamma),
    effects: data.effects,
  };
}

/**
 * One request for each target. A failed request stays, so `use()` gets the same rejected promise
 * on each render and its error boundary shows the failure. A request that left the cache when it
 * failed would start a new one on each render, without end.
 */
const catalogs = new Map<string, Promise<Catalog>>();
const failed = new WeakSet<Promise<Catalog>>();

function requestCatalog(target: string): Promise<Catalog> {
  const catalog = fetchCatalog(target);
  catalogs.set(target, catalog);
  catalog.catch(() => failed.add(catalog));
  return catalog;
}

/**
 * The catalog of `target` for `use()`: the same promise on each render, also after a failure.
 * `retryCatalogs` requests a failed catalog again.
 */
export function catalogResource(target: string): Promise<Catalog> {
  return catalogs.get(target) ?? requestCatalog(target);
}

/** The catalog of `target` for an action, which requests it again after a failed request. */
export function loadCatalog(target: string): Promise<Catalog> {
  const cached = catalogs.get(target);
  return cached && !failed.has(cached) ? cached : requestCatalog(target);
}

/** Lets the next `catalogResource` request each failed catalog again. */
export function retryCatalogs() {
  for (const [target, catalog] of catalogs) {
    if (failed.has(catalog)) catalogs.delete(target);
  }
}
