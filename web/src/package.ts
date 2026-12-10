import type { CardFile } from './card';
import {
  dataUrl,
  effectUrl,
  MAX_EFFECTS,
  type CatalogEffect,
  type Cover,
  type Effect,
  type ImportedEffect,
  type PackageEffect,
} from './catalog';
import type { LibraryCover } from './import/library';
import { effectFilename } from './import/names';
import {
  effectiveCover,
  grayCover,
  grayLookCover,
  individualCover,
  isCatalogEffect,
  nativeCover,
  nativeLook,
  NO_CUSTOMIZATIONS,
  type CoverScheme,
  type Customizations,
} from './packageCovers';
import { fetchFile, TransferError, type Progress } from './transfer';
import wasmUrl from './wasm/grkit_wasm_bg.wasm?url';

/** One file that the package needs. A download keeps its bytes for later packages. */
interface Transfer extends Progress {
  bytes: Promise<Uint8Array>;
}

const transfers = new Map<string, Transfer>();
/** Called on each received chunk and each retry, so a running build can report its progress. */
const watchers = new Set<() => void>();

function notify() {
  for (const watcher of watchers) watcher();
}

/** The download of `url`: a new one, or the one in progress or done. A failed one starts again. */
function transfer(url: string): Transfer {
  let item = transfers.get(url);
  if (!item) {
    const created: Transfer = { bytes: Promise.resolve(new Uint8Array()), received: 0, retrying: false };
    created.bytes = fetchFile(url, created, notify).catch((error: unknown) => {
      if (transfers.get(url) === created) transfers.delete(url);
      throw error;
    });
    transfers.set(url, created);
    item = created;
  }
  return item;
}

type Wasm = typeof import('./wasm/grkit_wasm.js');
let wasm: Promise<Wasm> | undefined;

/**
 * The packager, loaded once. Its module downloads like the other files, with a stall limit.
 * The page also uses it for the HALD image of the LUT import.
 */
export function loadWasm(): Promise<Wasm> {
  wasm ??= (async () => {
    const [module, bytes] = await Promise.all([
      import('./wasm/grkit_wasm.js'),
      transfer(wasmUrl).bytes,
    ]);
    await module.default({ module_or_path: bytes });
    return module;
  })().catch((error: unknown) => {
    wasm = undefined;
    throw error;
  });
  return wasm;
}

const buildUrl = (target: string) => dataUrl(`runtime/${target}/build.json`);
const guideUrl = (camera: string, language: string) => dataUrl(`guides/${camera}/${language}.pdf`);
const runtimeUrl = (target: string, path: string) => dataUrl(`runtime/${target}/sd/${path}`);
/** The site file of an official module. The release publishes each one once, for every camera. */
const moduleUrl = (id: string) => dataUrl(`modules/${id}.GRM`);

/**
 * The signed statement of the release for `camera` and its signature, which the release publishes
 * in `release/<camera>/`, or null when the site has none, as a local site without signing. On the
 * card they tell the service of the camera the official film looks and their covers.
 */
async function releaseEvidence(camera: string): Promise<[Uint8Array, Uint8Array] | null> {
  const file = async (name: string) => {
    const url = dataUrl(`release/${camera}/${name}`);
    try {
      const response = await fetch(url);
      return response.ok ? new Uint8Array(await response.arrayBuffer()) : null;
    } catch {
      // A lost connection, as for the other files of the package.
      throw new TransferError('network', url);
    }
  };
  const [statement, signature] = await Promise.all([file('RELEASE.JSON'), file('RELEASE.SIG')]);
  return statement && signature ? [statement, signature] : null;
}

/**
 * The runtime paths that `build.json` lists, read without the packager so that the files can
 * download while the packager loads. The packager checks each file against the manifest.
 */
function listedPaths(build: Uint8Array): string[] {
  try {
    const files: unknown = JSON.parse(new TextDecoder().decode(build)).files;
    return Array.isArray(files)
      ? files.flatMap((file) => (typeof file?.path === 'string' ? [file.path as string] : []))
      : [];
  } catch {
    return [];
  }
}

/**
 * Starts the downloads of a package for `camera` before the click on Download: the packager, the
 * runtime of each build in `targets`, and the guide. A later `buildPackage` uses them. Errors stay
 * silent here, and the build requests a failed file again.
 */
export function prefetchPackage(targets: readonly string[], camera: string, language: string): void {
  const ignore = () => {};
  loadWasm().catch(ignore);
  transfer(guideUrl(camera, language)).bytes.catch(ignore);
  for (const target of targets) {
    transfer(buildUrl(target))
      .bytes.then((build) => {
        for (const path of listedPaths(build)) {
          transfer(runtimeUrl(target, path)).bytes.catch(ignore);
        }
      })
      .catch(ignore);
  }
}

async function sha256(bytes: Uint8Array): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', bytes as Uint8Array<ArrayBuffer>);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, '0')).join('');
}

/** `bytes` with the icon of `cover`, whatever icon the file has. */
export async function withCoverIcon(bytes: Uint8Array, name: string, cover: Cover): Promise<Uint8Array> {
  const { iconPixels, relabelEffect } = await loadWasm();
  return relabelEffect(bytes, name, iconPixels(JSON.stringify(cover)));
}

/**
 * Site GRF bytes for a catalog effect, with its custom name and its cover (`effectiveCover`) baked
 * in. It checks the site file against the catalog checksum first, so a changed file is checked too.
 */
export async function catalogEffectBytes(
  effect: CatalogEffect,
  siteBytes: Uint8Array,
  customs: Customizations,
  scheme: CoverScheme = 'gray',
): Promise<Uint8Array> {
  if ((await sha256(siteBytes)) !== effect.sha256) {
    throw new Error(`Effect checksum mismatch: ${effect.id}`);
  }
  const name = customs.get(effect.id)?.name;
  const cover = effectiveCover(effect, customs, scheme);
  if (name === undefined && !cover) return siteBytes;
  const { iconPixels, relabelEffect } = await loadWasm();
  const icon = cover ? iconPixels(JSON.stringify(cover)) : undefined;
  return relabelEffect(siteBytes, name ?? effect.name, icon);
}

/**
 * The file that a write puts on the card for an import. A native look gets its individual cover,
 * else the cover of `scheme`, with its name; another import keeps its file.
 */
export async function importBytes(effect: ImportedEffect, scheme: CoverScheme): Promise<Uint8Array> {
  const base = nativeLook(effect.id)?.cover;
  if (effect.imported.kind !== 'native' || !base) return effect.imported.blob;
  const cover = nativeCover(effect.id, effect.cover, scheme) ?? grayCover(base);
  return withCoverIcon(effect.imported.blob, effect.name, cover);
}

/**
 * The imports as the import library of a write keeps them: a native look with the file and the
 * cover that the write gives it (`importBytes`), so the entry and the card file agree.
 */
export async function libraryImports(
  imports: readonly ImportedEffect[],
  scheme: CoverScheme,
): Promise<ImportedEffect[]> {
  return Promise.all(
    imports.map(async (effect) => {
      const base = nativeLook(effect.id)?.cover;
      if (effect.imported.kind !== 'native' || !base) return effect;
      const cover = nativeCover(effect.id, effect.cover, scheme) ?? grayLookCover(base);
      const blob = await importBytes(effect, scheme);
      return { ...effect, cover, imported: { ...effect.imported, blob } } as ImportedEffect;
    }),
  );
}

/**
 * The ADJ icon pixels that a write leaves for a site film look: its custom cover, else the gray
 * cover that the site file has.
 */
export async function expectedCoverIcon(cover: Cover, custom?: Cover): Promise<Uint8Array> {
  const { iconPixels } = await loadWasm();
  return iconPixels(JSON.stringify(custom ?? grayCover(cover)));
}

/** The icon pixels of `cover` as the camera draws them. */
export async function coverPixels(cover: Cover): Promise<Uint8Array> {
  const { iconPixels } = await loadWasm();
  return iconPixels(JSON.stringify(cover));
}

type Packager = InstanceType<Wasm['Package']>;

/**
 * A package with more effects than the camera loads (`MAX_EFFECTS`). The page lets the user check
 * at most that many, but a card can hold more, and its effects become the selection.
 */
export class TooManyEffects extends Error {
  constructor(readonly count: number) {
    super(`The package has ${count} effects, more than ${MAX_EFFECTS}`);
    this.name = 'TooManyEffects';
  }
}

/**
 * Assembles the package in the browser from the published runtime of each build in `targets`, in
 * release order, and the selected effects, then passes the packager to `finish`. The builds of a
 * camera have the same effects, so the effects come from the first build.
 * `camera` selects the ModeSet file. `modules` names the module files that the package holds.
 * `language` selects the installation guide, which the site publishes as `guides/<camera>/<language>.pdf`.
 * grkit-wasm checks each runtime file against `build.json` and each effect's format.
 * `onProgress` receives the number of bytes of the files of this package that have arrived, and
 * whether a file of it waits for a new attempt.
 * `recipes` is the recipe library (`RECIPES.BIN`) that the package puts in its package folder, or
 * null. INSTALL copies it to the data folder.
 * `leftOut` names the `.GRF` files of the site effects that the person did not choose. The package
 * lists them, and the camera does not list them, also when an earlier package put them there.
 * `covers` gives the customizations of site film looks, whose names and covers the package bakes
 * into the effect files, and `scheme` the cover of each site film look without an individual cover.
 * `imports` makes the import library from the customizations that the package holds, so another
 * browser gets them back. The library has no entry for a cover of the scheme: a card or a ZIP tells
 * the scheme by its effect files (`schemeOnCard`).
 */
async function assemble<T>(
  targets: readonly string[],
  camera: string,
  effects: readonly PackageEffect[],
  modules: readonly string[],
  language: string,
  imports: ImportLibraryOf,
  onProgress: (received: number, retrying: boolean) => void,
  finish: (builder: Packager) => T,
  recipes: Uint8Array | null = null,
  leftOut: readonly string[] = [],
  covers: Customizations = NO_CUSTOMIZATIONS,
  scheme: CoverScheme = 'gray',
): Promise<T> {
  // The packager refuses them too, but only after the downloads, and with no count for the page.
  if (effects.length > MAX_EFFECTS) throw new TooManyEffects(effects.length);
  const used = new Set<string>([wasmUrl]);
  const use = (url: string) => {
    used.add(url);
    return transfer(url).bytes;
  };
  const report = () => {
    let received = 0;
    let retrying = false;
    for (const url of used) {
      const item = transfers.get(url);
      received += item?.received ?? 0;
      retrying ||= item?.retrying ?? false;
    }
    onProgress(received, retrying);
  };
  watchers.add(report);
  try {
    // The packager, the runtime files, the guide, and the effects download at the same time.
    const ignore = () => {};
    for (const target of targets) {
      use(buildUrl(target))
        .then((build) => {
          for (const path of listedPaths(build)) use(runtimeUrl(target, path)).catch(ignore);
        })
        .catch(ignore);
    }
    const moduleBytes = Promise.all(modules.map((id) => use(moduleUrl(id))));
    moduleBytes.catch(ignore);
    const effectBytes = Promise.all(
      effects.map(async (effect) => {
        // A card effect and an import keep the icon of their file.
        if (effect.card) return effect.card.bytes;
        if (effect.imported) return importBytes(effect as ImportedEffect, scheme);
        const site = await use(effectUrl(targets[0]!, effect.file));
        return isCatalogEffect(effect) ? catalogEffectBytes(effect, site, covers, scheme) : site;
      }),
    );
    // The build awaits the effects later. Until then, a failure is not an unhandled rejection.
    effectBytes.catch(ignore);
    const [{ Package }, builds, guide, release] = await Promise.all([
      loadWasm(),
      Promise.all(targets.map((target) => use(buildUrl(target)))),
      use(guideUrl(camera, language)),
      releaseEvidence(camera),
    ]);
    report();
    const builder = new Package(builds[0]!);
    try {
      builder.setCamera(camera);
      builder.setLanguage(language);
      builder.setGuide(guide);
      if (recipes) builder.setRecipes(recipes);
      if (release) builder.setRelease(...release);
      for (const build of builds.slice(1)) builder.addBuild(build);
      for (const [number, target] of targets.entries()) {
        const paths = builder.runtimePaths(number);
        const files = await Promise.all(paths.map((path) => use(runtimeUrl(target, path))));
        for (const [index, bytes] of files.entries()) {
          builder.addRuntimeFile(number, paths[index]!, bytes);
        }
      }
      // `catalogEffectBytes` checked each site file before it changed the icon.
      const baked = await effectBytes;
      for (const bytes of baked) builder.addEffect(bytes);
      const library = await imports(libraryCovers(effects, baked, covers));
      if (library) builder.setImports(library);
      for (const file of leftOut) builder.leaveOutEffect(file);
      for (const bytes of await moduleBytes) {
        builder.addModule(bytes);
      }
      return finish(builder);
    } finally {
      builder.free();
    }
  } catch (error) {
    // A file can be stale after a deployment, so a new attempt downloads them all again.
    for (const url of used) {
      if (url !== wasmUrl) transfers.delete(url);
    }
    throw error;
  } finally {
    watchers.delete(report);
  }
}

/**
 * The customizations of the site film looks among `effects`, each with its file in the package
 * (`baked`, in the order of `effects`), for the import library: custom names and individual
 * covers (`individualCover`). A cover of the scheme has no entry.
 */
export function libraryCovers(
  effects: readonly PackageEffect[],
  baked: readonly Uint8Array[],
  custom: Customizations,
): LibraryCover[] {
  return effects.flatMap((effect, index) => {
    const own = isCatalogEffect(effect) ? custom.get(effect.id) : undefined;
    const name = own?.name;
    const cover = own && individualCover((effect as CatalogEffect).cover, own.cover);
    return name !== undefined || cover
      ? [{ ...(name !== undefined && { name }), ...(cover && { cover }), effect: baked[index]! }]
      : [];
  });
}

/**
 * Makes the import library of a package (`encodeLibrary`) from the customizations that it holds,
 * or gives null for a package without one.
 */
export type ImportLibraryOf = (covers: readonly LibraryCover[]) => Promise<Uint8Array | null>;

/** Builds GRKit.zip in the browser. See `assemble` for the arguments. */
export function buildPackage(
  targets: readonly string[],
  camera: string,
  effects: readonly PackageEffect[],
  modules: readonly string[],
  language: string,
  imports: ImportLibraryOf,
  onProgress: (received: number, retrying: boolean) => void,
  recipes: Uint8Array | null = null,
  leftOut: readonly string[] = [],
  covers: Customizations = NO_CUSTOMIZATIONS,
  scheme: CoverScheme = 'gray',
): Promise<Blob> {
  return assemble(
    targets,
    camera,
    effects,
    modules,
    language,
    imports,
    onProgress,
    (builder) => {
      const zip = builder.build();
      return new Blob([zip as Uint8Array<ArrayBuffer>], { type: 'application/zip' });
    },
    recipes,
    leftOut,
    covers,
    scheme,
  );
}

/**
 * The files that the same package puts on the card, at their paths from the card root: the
 * `SD_ROOT` of the verified GRKit.zip. See `assemble` for the arguments.
 */
export function buildCardFiles(
  targets: readonly string[],
  camera: string,
  effects: readonly PackageEffect[],
  modules: readonly string[],
  language: string,
  imports: ImportLibraryOf,
  onProgress: (received: number) => void,
  recipes: Uint8Array | null = null,
  leftOut: readonly string[] = [],
  covers: Customizations = NO_CUSTOMIZATIONS,
  scheme: CoverScheme = 'gray',
): Promise<CardFile[]> {
  return assemble(
    targets,
    camera,
    effects,
    modules,
    language,
    imports,
    onProgress,
    (builder) =>
      builder.cardFiles().map((file) => {
        const item = { path: file.path, bytes: file.bytes };
        file.free();
        return item;
      }),
    recipes,
    leftOut,
    covers,
    scheme,
  );
}

/** The file name of an effect on the card, the same in a package and in the library. */
export async function effectFile(effect: Effect): Promise<string> {
  return effect.imported ? effectFilename(effect.id) : effect.file;
}

/** The label of an effect file on a card, or null for a file that is not an effect. */
export async function effectLabel(
  bytes: Uint8Array,
): Promise<{ id: string; name: string; icon: Uint8Array; monochrome: boolean } | null> {
  const wasm = await loadWasm();
  let label;
  try {
    label = wasm.effectLabel(bytes);
  } catch {
    return null;
  }
  try {
    return { id: label.id, name: label.name, icon: label.icon, monochrome: label.monochrome };
  } finally {
    label.free();
  }
}

/** The files that turn SD scripts off on `camera`, at their paths from the card root. */
export async function scriptsOffCardFiles(camera: string): Promise<CardFile[]> {
  const wasm = await loadWasm();
  return wasm.scriptsOffFiles(camera).map((file) => {
    const item = { path: file.path, bytes: file.bytes };
    file.free();
    return item;
  });
}

/** The ZIP that turns SD scripts off on `camera`: its ModeSet file with the disable command. */
export async function buildScriptsOff(camera: string): Promise<Blob> {
  const module = await loadWasm();
  return new Blob([module.scriptsOffPackage(camera) as Uint8Array<ArrayBuffer>], {
    type: 'application/zip',
  });
}

/**
 * The file name of a downloaded package: the GRKit version, the camera, and the local time of the
 * download, such as `GRKit-1.4.2-GR-III-20261105-1830.zip`, so the user can tell downloads apart.
 * `camera` is the name of a camera entry: its first model, such as `GR III` of
 * `GR III / GR III HDF`, names the file.
 */
export function packageFilename(version: string, camera: string, time: Date): string {
  const two = (value: number) => String(value).padStart(2, '0');
  const date = `${time.getFullYear()}${two(time.getMonth() + 1)}${two(time.getDate())}`;
  const model = (camera.split(' / ')[0] ?? camera).trim().replace(/\s+/g, '-');
  return `GRKit-${version}-${model}-${date}-${two(time.getHours())}${two(time.getMinutes())}.zip`;
}

/** Starts the download of a blob as a file. */
export function save(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.click();
  // Some browsers read the URL after the click returns.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
