import { Suspense, use, useCallback, useRef, useState, type ReactNode } from 'react';
import {
  trackCardUninstall,
  trackCardWrite,
  trackDownload,
  trackDownloadError,
  trackScriptsOff,
} from './analytics';
import { suggestOwnBrowser } from './browser';
import {
  applyChanges,
  cardBuilds,
  cardModules,
  pickCard,
  planChanges,
  readFile,
  RECIPE_FILE,
  RECIPES_PACKAGE,
  removeGrkit,
  SHUTDOWN_PICTURE,
  removeModesetFiles,
  writeFiles,
  type CardChanges,
  type CardDirectory,
} from './card';
import { canWriteCards, isMobileDevice, suggestCardHint, type DeviceNavigator } from './device';
import { allowCard, forgetLastCard, saveLastCard } from './cardStore';
import {
  changedOnCard,
  coverLibraryAdds,
  extraCardEffects,
  libraryChanges,
  openSession,
  packageEffects as cardPackageEffects,
  schemeOnCard,
  withFamily,
  type CardSession,
} from './cardSession';
import {
  cardCustomizations,
  loadCoverScheme,
  loadCustomizations,
  mergeCustomizations,
  restoredCustomizations,
  withCustomNames,
  saveCoverScheme,
  saveCustomizations,
  withCustomization,
  type LibraryItem,
} from './customCovers';
import {
  cameraForCard,
  CAMERAS,
  camerasForCard,
  firmwareForTarget,
  MODESET_TOKEN,
  PREVIEW_TARGET,
  type Camera,
} from './cameras';
import {
  catalogResource,
  loadCatalog,
  retryCatalogs,
  MAX_EFFECTS,
  type Catalog,
  type CardEffect,
  type ImportedEffect,
  type PackageEffect,
} from './catalog';
import {
  CardChangesView,
  CardUninstall,
  StartSection,
  UninstallSection,
  type CardMessage,
  type CardTask,
  type InstallMode,
} from './components/CardPanel';
import { ChangeBadge, EffectsSection } from './components/EffectsSection';
import { CopyLink } from './components/CopyLink';
import { PackageOpen, type PackageStatus } from './components/PackageOpen';
import { RecipesSection } from './components/RecipesSection';
import { ShutdownSection } from './components/ShutdownSection';
import { ErrorBoundary } from './components/ErrorBoundary';
import { FastbootHint } from './components/FastbootHint';
import { VideoHint } from './components/VideoHint';
import { RichText } from './components/RichText';
import { FEATURE_BOARD, Footer, Masthead, RELEASE_URL, SUPPORT_FORM } from './components/SiteChrome';
import { TermsNote } from './components/TermsNote';
import { grSnapUrl, guideUrl } from './links';
import { fastbootPath, installPath, pagePath } from './languagePage';
import { loadFonts } from './fonts';
import { encodeLibrary, IMPORTS_FILE, nativeTone, readLibrary, withDetails } from './import/library';
import { restoreImports } from './import/lut';
import { importsForCamera, NATIVE_LOOKS, nativeLooksFor, selectionForCamera } from './import/native';
import { isLutImportId } from './import/names';
import { deleteImport, saveImport, updateImport } from './import/store';
import { applyLanguage, guideLanguage, sentences, STRINGS, type Language, type Strings } from './i18n';
import { ALL_MODULES, MODULES, planModules, type ModuleKey } from './modules';
import {
  buildCardFiles,
  buildPackage,
  buildScriptsOff,
  coverPixels,
  effectLabel,
  libraryImports,
  prefetchPackage,
  packageFilename,
  save,
  scriptsOffCardFiles,
  TooManyEffects,
} from './package';
import { packageCard } from './packageCard';
import { individualCover, nativeLook, type CoverScheme, type Customization, type Customizations } from './packageCovers';
import { useRecipeLibrary } from './recipeLibrary';
import {
  writeRecipeFile,
  familyOf,
  effectCode,
  withPreset,
  cameraOrder,
  type Family,
  type Recipe,
} from './recipes';
import { installGuide } from './resources';
import { pictureChange, type PictureChoice } from './shutdownPicture';
import { loadSelection, resolveSelection, saveSelection, type Selection } from './selection';
import { TransferError } from './transfer';

type Build =
  | { state: 'idle' }
  | { state: 'building'; received: number; retrying: boolean }
  | { state: 'ready' }
  | { state: 'failed'; problem: PackageProblem };

/**
 * Why the page could not make a package: more effects than the camera loads, a site file that did
 * not arrive, or another error, which a new page can fix when the site changed since it loaded.
 */
type PackageProblem = { kind: 'effects'; count: number } | { kind: 'network' } | { kind: 'other' };

function packageProblem(error: unknown): PackageProblem {
  if (error instanceof TooManyEffects) return { kind: 'effects', count: error.count };
  if (error instanceof TransferError) return { kind: 'network' };
  return { kind: 'other' };
}

/** The text of a package that the page could not make, for the ZIP or for a card write. */
function packageErrorText(problem: PackageProblem, t: Strings, card: boolean): string {
  switch (problem.kind) {
    case 'effects':
      return t.tooManyLooks(problem.count, MAX_EFFECTS);
    case 'network':
      return card ? t.cardDownloadError : t.buildError;
    case 'other':
      return card ? t.cardPrepareError : t.buildFailed;
  }
}

/** Megabytes with one decimal, as the progress text shows them. */
const megabytes = (bytes: number) => (bytes / 1_000_000).toFixed(1);

/** The installer of a language: the card or the ZIP, the camera, the modules, the film looks, and the steps. */
/**
 * A ref for a section heading that an address can name, such as /install#recipes-label from the
 * home page. The page renders after its data loads, so the browser looked for the anchor before
 * the heading existed. The heading scrolls itself into view when it appears, once for each page
 * load, and again while the sections above it grow as they load, until the person scrolls or
 * ANCHOR_SETTLE_MS passes.
 */
let anchorShown = false;
const ANCHOR_SETTLE_MS = 3000;
function scrollToAnchor(heading: HTMLElement | null) {
  if (!heading || anchorShown || decodeURIComponent(location.hash.slice(1)) !== heading.id) return;
  anchorShown = true;
  heading.scrollIntoView();
  const resize = new ResizeObserver(() => heading.scrollIntoView());
  const stop = () => {
    resize.disconnect();
    clearTimeout(timer);
    for (const kind of ['wheel', 'touchstart', 'keydown', 'pointerdown'] as const) removeEventListener(kind, stop);
  };
  const timer = setTimeout(stop, ANCHOR_SETTLE_MS);
  for (const kind of ['wheel', 'touchstart', 'keydown', 'pointerdown'] as const) addEventListener(kind, stop, { passive: true });
  resize.observe(document.body);
}

export function InstallPage({
  initialLanguage,
  initialImports = [],
  initialCard = null,
}: {
  /** The language of the page address. */
  initialLanguage: Language;
  initialImports?: readonly ImportedEffect[];
  /** The card connected on an earlier visit, which a click reconnects. */
  initialCard?: CardDirectory | null;
}) {
  const [language, setLanguage] = useState<Language>(initialLanguage);
  const [cameraKey, setCameraKey] = useState(CAMERAS[0]!.key);
  // The ZIP download has no card to read the effects from, so the choice of the last visit
  // comes back.
  const [selection, setSelection] = useState<Selection>(() => loadSelection(browserStorage()));
  const [enabled, setEnabled] = useState<ReadonlySet<ModuleKey>>(ALL_MODULES);
  // Effects fitted from LUTs and native looks read on this page. This browser keeps them for the
  // next visit.
  const [allImported, setImported] = useState<readonly ImportedEffect[]>(initialImports);
  const [build, setBuild] = useState<Build>({ state: 'idle' });
  // A retry of a failed catalog request clears the error boundaries that use the catalog.
  const [catalogAttempt, setCatalogAttempt] = useState(0);
  // A newer build or a changed selection makes the result of an older build stale.
  const buildRun = useRef(0);
  const [mode, setMode] = useState<InstallMode>(initialMode);
  const [packageStatus, setPackageStatus] = useState<PackageStatus>({ state: 'idle' });
  // The connected SD card. The page changes it only when the user confirms the changes.
  const [card, setCard] = useState<CardSession | null>(null);
  const [lastCard, setLastCard] = useState<CardDirectory | null>(initialCard);
  const [cardTask, setCardTask] = useState<CardTask>({ kind: 'idle' });
  const [connectMessage, setConnectMessage] = useState<CardMessage>(null);
  const [applyMessage, setApplyMessage] = useState<CardMessage>(null);
  const [removeMessage, setRemoveMessage] = useState<CardMessage>(null);
  // The section whose action runs, so that only it shows the progress.
  const [taskArea, setTaskArea] = useState<'apply' | 'remove'>('apply');
  // A newer connection makes the result of an older card task stale.
  const cardRun = useRef(0);
  // The names and covers that the user gave site film looks. Without one, a site film look has its
  // site name and the cover of the scheme.
  const [customizations, setCustomizations] = useState<Customizations>(() =>
    loadCustomizations(browserStorage()),
  );
  // The cover scheme of site film looks without a custom cover. A card or a ZIP that the page
  // reads tells it (`schemeOnCard`); this browser keeps it for downloads.
  const [scheme, setScheme] = useState<CoverScheme>(() => loadCoverScheme(browserStorage()));
  // Film looks on the card whose file differs from what a write puts there (`changedOnCard`).
  const [cardUpdates, setCardUpdates] = useState<ReadonlySet<string>>(() => new Set());
  /** The shutdown picture that the user made on this page, or its removal from the card. */
  const [picture, setPicture] = useState<PictureChoice>(null);
  const cardUpdateRun = useRef(0);

  const t = STRINGS[language];
  const packageOpen = <PackageOpen strings={t} status={packageStatus} onOpen={openPackage} />;
  // An app browser, such as WeChat's, often saves no GRKit.zip, so the page asks for a browser.
  const appBrowser = suggestOwnBrowser();
  // Without an app browser, the page tells how to write to the card: on a computer from a phone,
  // or in Chrome or Edge from another computer browser.
  const cardHintKind = suggestCardHint();
  // GR Snap is a phone app: the page names it on a computer, where the phone is not in use.
  const onComputer = typeof navigator !== 'undefined' && !isMobileDevice(navigator as DeviceNavigator);
  const camera = CAMERAS.find((item) => item.key === cameraKey) ?? CAMERAS[0]!;
  const support = camera.support;
  const targets = support?.targets;
  const available = support?.modules ?? [];
  // The imports that the camera can use. The others stay for a later change of camera, but the
  // list, the selection count, the package, and the card leave them out.
  const imported = importsForCamera(allImported, camera.key);
  const cardExtra = extraCardEffects(card?.extra ?? [], imported);
  // A card with GRKit fixes the camera: an update or a change keeps the camera of the card. One
  // build runs on two entries, such as GR III and GR IIIx, so the user can still pick between them.
  // Only the card mode uses the card.
  const active = mode === 'card' ? card : null;
  // Uninstall shows for a card with GRKit, for the files that turned SD scripts off, and for the
  // result of the last uninstall.
  const showUninstall =
    !!active &&
    (active.state.install !== 'none' || active.state.modeset?.command === 'off' || !!removeMessage);
  const cardCameras =
    active && active.state.install !== 'none'
      ? camerasForCard(cardBuilds(active.state), active.state.rootNames)
      : null;
  const lockedCameras = cardCameras && cardCameras.length > 0 ? cardCameras : null;
  // With a card whose GRKit tells its camera, the card facts show the camera instead of the
  // camera section.
  const cardCamera =
    active && lockedCameras
      ? {
          options: lockedCameras,
          selected: camera,
          firmware: firmwareForTarget(camera, oneBuild(cardBuilds(active.state))),
        }
      : null;
  // Before the first change, every catalog effect is checked, so the count is not 0.
  const plan = planModules(enabled, selection?.size ?? 1, available);
  const family = familyOf(camera.key);
  const recipeLibrary = useRecipeLibrary({
    family,
    inPackage: plan.modules.includes('RECIPES'),
    storage: browserStorage,
    onChange: resetBuild,
  });

  function prefetch() {
    if (targets) prefetchPackage(targets, camera.id, guideLanguage(language));
  }

  // When the effects come into view, the package files start to download, so Download is quick
  // on a slow connection. A change of camera or language observes again for the new files.
  const prefetchInView = useCallback(
    (section: HTMLElement | null) => {
      if (!section || !targets) return;
      const observer = new IntersectionObserver(
        (entries) => {
          if (entries.some((entry) => entry.isIntersecting)) {
            observer.disconnect();
            prefetchPackage(targets, camera.id, guideLanguage(language));
          }
        },
        { rootMargin: '200px 0px' },
      );
      observer.observe(section);
      return () => observer.disconnect();
    },
    [targets, camera.id, language],
  );

  function chooseLanguage(next: Language) {
    loadFonts(next);
    applyLanguage(next, 'install');
    setLanguage(next);
  }

  /** A change of the selection makes the result of a download or a card write stale. */
  function resetBuild() {
    buildRun.current += 1;
    setBuild({ state: 'idle' });
    setApplyMessage(null);
  }

  function chooseCamera(key: Camera['key']) {
    setCameraKey(key);
    if (selection) {
      const next = selectionForCamera(selection, key);
      if (next !== selection) keepSelection(next);
    }
    resetBuild();
    // The recipe file holds no camera line, and one card fits GR IV and GR IV Monochrome, so the
    // recipes of the card are read again for the line of the chosen camera.
    const of = familyOf(key);
    if (card && of !== familyOf(camera.key)) void readCardRecipes(card, of);
  }

  /** Reads the recipes of the card `session` again for the camera line `of`. */
  async function readCardRecipes(session: CardSession, of: Family) {
    const run = cardRun.current;
    const next = await withFamily(session, of);
    if (run !== cardRun.current) return;
    setCard((current) => (current === session ? next : current));
    if (next.recipes) recipeLibrary.adoptCard(of, next.recipes);
  }

  function keepSelection(next: ReadonlySet<string>) {
    setSelection(next);
    saveSelection(browserStorage(), next);
  }

  function changeSelection(next: ReadonlySet<string>) {
    keepSelection(next);
    resetBuild();
  }

  /**
   * Recomputes which film looks on the card a write changes. The state of this render can be
   * older than a change that the caller just made, so the caller gives the new customizations,
   * scheme or imports.
   * A newer call makes the result of an older one stale.
   */
  async function refreshCardUpdates(
    session: CardSession | null,
    {
      customs = customizations,
      cover = scheme,
      imports = imported,
    }: { customs?: Customizations; cover?: CoverScheme; imports?: readonly ImportedEffect[] } = {},
  ) {
    const run = ++cardUpdateRun.current;
    if (!session) {
      setCardUpdates(new Set());
      return;
    }
    try {
      const catalog = (await loadCatalog(PREVIEW_TARGET)).effects;
      const changed = await changedOnCard(session, catalog, imports, customs, cover);
      if (run === cardUpdateRun.current) setCardUpdates(changed);
    } catch (error) {
      console.warn(error);
      if (run === cardUpdateRun.current) setCardUpdates(new Set());
    }
  }

  /** Keeps `customs` as the customizations of site film looks. */
  function keepCustomizations(customs: Customizations) {
    setCustomizations(customs);
    saveCustomizations(browserStorage(), customs);
  }

  /** Keeps `customs` as the customizations of site film looks after a change by the user. */
  function changeCustomizations(customs: Customizations) {
    keepCustomizations(customs);
    resetBuild();
    void refreshCardUpdates(card, { customs });
  }

  /** Keeps `next` as the cover scheme. */
  function keepScheme(next: CoverScheme) {
    setScheme(next);
    saveCoverScheme(browserStorage(), next);
  }

  /** Keeps `next` as the cover scheme after a change by the user. */
  function changeScheme(next: CoverScheme) {
    keepScheme(next);
    resetBuild();
    void refreshCardUpdates(card, { cover: next });
  }

  /** Gives a site film look a name and a cover; an empty customization makes it the site's again. */
  function customize(id: string, custom: Customization) {
    changeCustomizations(withCustomization(customizations, id, custom));
  }

  /** The imports after a change, as the next render has them. */
  function changeImports(next: readonly ImportedEffect[]) {
    setImported(next);
    resetBuild();
    void refreshCardUpdates(card, { imports: importsForCamera(next, camera.key) });
  }

  // The effects section checks an import (`selectImport`). An import with the ID of an earlier
  // one, such as a native look read again, takes its place.
  function addImported(effects: readonly ImportedEffect[]) {
    const ids = new Set(effects.map((effect) => effect.id));
    changeImports([...allImported.filter((item) => !ids.has(item.id)), ...effects]);
    for (const effect of effects) void saveImport(effect);
  }

  // A new name or icon keeps the import in its place and keeps its ID.
  function editImported(effect: ImportedEffect) {
    changeImports(allImported.map((item) => (item.id === effect.id ? effect : item)));
    void updateImport(effect);
  }

  function removeImported(effect: ImportedEffect) {
    changeImports(allImported.filter((item) => item !== effect));
    void deleteImport(effect.id);
    if (selection?.has(effect.id)) {
      const next = new Set(selection);
      next.delete(effect.id);
      changeSelection(next);
    }
  }

  function toggleModule(key: ModuleKey) {
    const next = new Set(enabled);
    if (!next.delete(key)) {
      next.add(key);
    }
    setEnabled(next);
    resetBuild();
  }

  const [scriptsOff, setScriptsOff] = useState<'idle' | 'building' | 'failed'>('idle');

  async function downloadScriptsOff() {
    setScriptsOff('building');
    try {
      save(await buildScriptsOff(camera.id), 'GRKit-scripts-off.zip');
      trackScriptsOff(camera);
      setScriptsOff('idle');
    } catch (error) {
      console.error(error);
      setScriptsOff('failed');
    }
  }

  /**
   * The checked effects of the table. The builds of a camera have the same effects, so the first
   * build's catalog serves the package. Imported effects do not depend on the target.
   */
  async function checkedEffects(): Promise<PackageEffect[]> {
    const catalog = (await loadCatalog(targets![0]!)).effects;
    const others = [...imported, ...cardExtra];
    const checked = resolveSelection(
      selection,
      catalog.map((effect) => effect.id),
      others.map((effect) => effect.id),
    );
    return [...catalog, ...others].filter((effect) => checked.has(effect.id));
  }

  /** The effects of the package: the checked ones, or none while Film Look is off. */
  const packageEffects = () => (plan.includeEffects ? checkedEffects() : Promise.resolve([]));

  /**
   * The `.GRF` files of the site effects that `effects` leaves out, while Film Look is on: the
   * camera then does not list them, also when an earlier package put them on the card.
   */
  async function leftOutEffects(effects: readonly PackageEffect[]): Promise<string[]> {
    if (!plan.includeEffects) return [];
    const chosen = new Set(effects.map((effect) => effect.id));
    return (await loadCatalog(targets![0]!)).effects
      .filter((effect) => !chosen.has(effect.id))
      .map((effect) => effect.file);
  }

  /** Opens the card picker, then reads the card that the user picks. */
  async function connectCard() {
    let root;
    try {
      root = await pickCard();
    } catch (error) {
      if (errorName(error) !== 'AbortError') {
        console.error(error);
        setConnectMessage({
          tone: 'error',
          lines: [errorName(error) === 'NotAllowedError' ? t.cardPermission : t.cardConnectError],
        });
      }
      return;
    }
    await openCard(root);
  }

  /** Reads the card of an earlier visit again, after the user allows editing it. */
  async function reconnectCard() {
    if (!lastCard) return;
    try {
      if (!(await allowCard(lastCard))) {
        setConnectMessage({ tone: 'error', lines: [t.cardPermission] });
        return;
      }
    } catch (error) {
      console.error(error);
      setConnectMessage({ tone: 'error', lines: [t.cardNotInserted] });
      return;
    }
    await openCard(lastCard, t.cardNotInserted);
  }

  /**
   * Shows what a card or a package holds: its camera, its modules, and its effects as the
   * selection. Returns the camera.
   */
  function adoptCard(session: CardSession): Camera {
    const state = session.state;
    const fit = cameraForCard(camera, cardBuilds(state), state.rootNames) ?? camera;
    setCameraKey(fit.key);
    if (state.install !== 'none') {
      keepSelection(new Set(session.effects.keys()));
      const ids = new Set(cardModules(state));
      setEnabled(new Set(MODULES.filter((module) => ids.has(module.id)).map((module) => module.key)));
    }
    return fit;
  }

  /**
   * Adds what a card or a package keeps and this browser lacks: the LUT imports and native looks
   * of its import library, or without one, its effect files of LUT imports, the custom covers of
   * site film looks whose file still has them, and the custom names of site film looks. `source`
   * names the card or the ZIP. The effect files tell the cover scheme (`schemeOnCard`). A card adds
   * the customizations that this browser lacks; a ZIP restore (`restore`) replaces those of the
   * site film looks that it holds. Returns the added imports, and the imports, the customizations
   * and the scheme of the page after the change.
   */
  async function adoptImports(
    root: CardDirectory,
    session: CardSession,
    source: string,
    catalog: Catalog,
    restore = false,
  ): Promise<{
    added: ImportedEffect[];
    imports: readonly ImportedEffect[];
    custom: Customizations;
    cover: CoverScheme;
  }> {
    const library = await readFile(root, IMPORTS_FILE);
    const entries = library ? await readLibrary(library).catch(() => []) : [];
    // The details join the restored imports by the ID of each library effect.
    const items: (LibraryItem & { effect: Uint8Array })[] = [];
    for (const entry of entries) {
      const label = await effectLabel(entry.effect);
      if (label) items.push({ id: label.id, details: entry.details, effect: entry.effect });
    }
    const cardCustoms = await cardCustomizations(
      items,
      catalog.effects,
      async (id) => {
        const bytes = session.contents?.get(id);
        return (bytes && (await effectLabel(bytes))) || undefined;
      },
      coverPixels,
    );
    const held = new Set(catalog.effects.filter((effect) => session.effects.has(effect.id)).map((effect) => effect.id));
    const custom = restore
      ? restoredCustomizations(customizations, cardCustoms, held)
      : mergeCustomizations(customizations, cardCustoms);
    if (restore || cardCustoms.size > 0) keepCustomizations(custom);
    // The built-in looks with an individual cover on the card: site film looks with a custom cover,
    // and native looks whose entry records another cover than their gray and film box covers.
    const individual = new Set([
      ...[...cardCustoms].filter(([, own]) => own.cover).map(([id]) => id),
      ...items
        .filter((item) => item.details.kind === 'native' && individualCover(nativeLook(item.id)?.cover, item.details.cover))
        .map((item) => item.id),
    ]);
    const cover = await schemeOnCard(session, [...catalog.effects, ...NATIVE_LOOKS], individual, scheme);
    keepScheme(cover);
    if (!catalog.baseGamma) return { added: [], imports: allImported, custom, cover };
    const details = new Map(items.map((item) => [item.id, item.details] as const));
    const files = [
      ...items
        .filter((item) => item.details.kind !== 'cover')
        .map((item) => ({ bytes: item.effect, tone: nativeTone(item.details) })),
      ...session.extra
        .filter((effect) => isLutImportId(effect.id))
        .map((effect) => ({ bytes: effect.card.bytes })),
    ];
    const { effects } = await restoreImports(
      files,
      source,
      catalog.baseGamma,
      [...catalog.effects, ...allImported].map((effect) => effect.id),
      new AbortController().signal,
    );
    const added = effects.map((effect) => withDetails(effect, details.get(effect.id)));
    if (added.length === 0) return { added, imports: allImported, custom, cover };
    const ids = new Set(added.map((effect) => effect.id));
    const imports = [...allImported.filter((item) => !ids.has(item.id)), ...added];
    setImported(imports);
    for (const effect of added) void saveImport(effect);
    return { added, imports, custom, cover };
  }

  /** Reads a GRKit.zip of an earlier download as the card that it makes, or fails for another file. */
  async function readPackage(file: File) {
    const root = await packageCard(file);
    const catalog = await loadCatalog(PREVIEW_TARGET);
    const session = await openSession(root, [...catalog.effects, ...imported], family);
    if (session.state.install !== 'current') throw new Error('The ZIP is not a GRKit package');
    return { root, session, catalog };
  }

  /**
   * True when `session` installs a native look that neither this browser nor `added` has: a look
   * unlocked before the page kept it in the import library, so it needs an unlock again.
   */
  const lockedLooks = (session: CardSession, added: readonly ImportedEffect[]) =>
    NATIVE_LOOKS.some(
      (look) =>
        session.effects.has(look.id) &&
        !allImported.some((effect) => effect.id === look.id) &&
        !added.some((effect) => effect.id === look.id),
    );

  /** Reads a GRKit.zip of an earlier download and shows what it holds, as a card does. */
  async function openPackage(file: File) {
    setPackageStatus({ state: 'reading' });
    try {
      const { root, session, catalog } = await readPackage(file);
      const fit = adoptCard(session);
      const { added } = await adoptImports(root, session, file.name, catalog, true);
      // The package works without its recipes, so a damaged library adds none.
      const recipes = await recipeLibrary.restorePackage(root).catch((error) => {
        console.warn(error);
        return { count: 0, family: null };
      });
      // A package fits GR IV and GR IV Monochrome; the camera line of its recipes tells which.
      const line = recipes.family;
      if (line && line !== familyOf(fit.key)) {
        const other = camerasForCard(cardBuilds(session.state), session.state.rootNames)?.find(
          (item) => familyOf(item.key) === line,
        );
        if (other) setCameraKey(other.key);
      }
      resetBuild();
      setPackageStatus({
        state: 'done',
        added: added.length,
        recipes: recipes.count,
        locked: lockedLooks(session, added),
      });
    } catch (error) {
      console.error(error);
      setPackageStatus({ state: 'error' });
    }
  }

  /** Reads the card and shows what it holds as the selection. `failure` is the error text. */
  async function openCard(root: CardDirectory, failure = t.cardConnectError) {
    const run = (cardRun.current += 1);
    setCardTask({ kind: 'reading' });
    setConnectMessage(null);
    setApplyMessage(null);
    setRemoveMessage(null);
    try {
      const catalog = await loadCatalog(PREVIEW_TARGET);
      const opened = await openSession(root, [...catalog.effects, ...imported], family);
      if (run !== cardRun.current) return;
      const fit = adoptCard(opened);
      // The recipes of the camera are those of its recipe file: the page shows and edits them.
      const session = await withFamily(opened, familyOf(fit.key));
      if (run !== cardRun.current) return;
      recipeLibrary.dropCardChoice();
      if (session.recipes) recipeLibrary.adoptCard(familyOf(fit.key), session.recipes);
      setCard(session);
      setLastCard(root);
      void saveLastCard(root);
      resetBuild();
      if (fit.support) prefetchPackage(fit.support.targets, fit.id, guideLanguage(language));
      // The imports and the custom covers of an earlier browser come back with the card. The
      // card works without them.
      const adopted = await adoptImports(root, session, root.name, catalog).catch((error) => {
        console.warn(error);
        return null;
      });
      if (run === cardRun.current) {
        await refreshCardUpdates(session, {
          customs: adopted?.custom ?? customizations,
          cover: adopted?.cover ?? scheme,
          imports: importsForCamera(adopted?.imports ?? allImported, fit.key),
        });
      }
    } catch (error) {
      console.error(error);
      if (run === cardRun.current) setConnectMessage({ tone: 'error', lines: [failure] });
    } finally {
      if (run === cardRun.current) setCardTask({ kind: 'idle' });
    }
  }

  /** Runs one action of Remove GRKit on the connected card, then reads the card again. */
  async function removeAction(
    task: CardTask,
    action: (session: CardSession) => Promise<void>,
    done: readonly string[],
  ) {
    if (!card) return;
    const session = card;
    const run = cardRun.current;
    setApplyMessage(null);
    setRemoveMessage(null);
    setTaskArea('remove');
    setCardTask(task);
    try {
      await action(session);
      const catalog = await loadCatalog(PREVIEW_TARGET);
      const next = await openSession(session.root, [...catalog.effects, ...imported], family);
      if (run !== cardRun.current) return;
      setCard(next);
      setRemoveMessage({ tone: 'ok', lines: done });
    } catch (error) {
      console.error(error);
      if (run === cardRun.current) setRemoveMessage({ tone: 'error', lines: cardErrorLines(error, t, false) });
    } finally {
      if (run === cardRun.current) setCardTask({ kind: 'idle' });
    }
  }

  const uninstallCard = (data: boolean, scriptsOff: boolean) =>
    removeAction(
      { kind: 'finishing' },
      async (session) => {
        await removeGrkit(session.root, data);
        if (scriptsOff) await writeFiles(session.root, await scriptsOffCardFiles(camera.id));
        trackCardUninstall(camera, data, scriptsOff);
      },
      scriptsOff ? [t.uninstallDone, t.scriptsOffNext] : [t.uninstallDone],
    );

  const scriptsOffCard = () =>
    removeAction(
      { kind: 'writing', written: 0, total: 2 },
      async (session) => {
        await writeFiles(session.root, await scriptsOffCardFiles(camera.id));
        trackScriptsOff(camera);
      },
      [t.scriptsOffDone],
    );

  const cleanModeset = () =>
    removeAction(
      { kind: 'finishing' },
      (session) => removeModesetFiles(session.root, session.state),
      [t.modesetCleaned],
    );

  function chooseMode(next: InstallMode) {
    setMode(next);
    saveMode(next);
    setApplyMessage(null);
    setRemoveMessage(null);
  }

  function disconnectCard() {
    cardRun.current += 1;
    cardUpdateRun.current += 1;
    setCard(null);
    setCardUpdates(new Set());
    setLastCard(null);
    void forgetLastCard();
    setConnectMessage(null);
    setApplyMessage(null);
    setRemoveMessage(null);
  }

  /** The changes from the card to the selection: `checked` gives the checked effect IDs. */
  function cardChanges(session: CardSession, checked: readonly string[]): CardChanges {
    const changes = planChanges(
      session.state,
      __GRKIT_VERSION__,
      plan.modules,
      plan.includeEffects
        ? { before: [...session.effects.keys()], after: checked, changed: [...cardUpdates] }
        : null,
      recipeLibrary.cardChange(session),
      pictureChange(session.state.shutdownPicture, picture),
    );
    return session.written && changes.grkit === 'update' ? { ...changes, grkit: 'same' } : changes;
  }

  /** Writes the changes that the user confirmed, then reads the card again. */
  async function applyCard() {
    if (!card || !targets) return;
    const session = card;
    const run = cardRun.current;
    setApplyMessage(null);
    setRemoveMessage(null);
    setTaskArea('apply');
    setCardTask({ kind: 'preparing', received: 0 });
    // Until the write starts, the card is as it was.
    let writing = false;
    try {
      const checked = await checkedEffects();
      const effects = plan.includeEffects ? cardPackageEffects(checked) : [];
      const catalog = await loadCatalog(PREVIEW_TARGET);
      // Fresh differences, so a write right after a change of the covers still rewrites the files.
      const changedFiles = plan.includeEffects
        ? await changedOnCard(session, catalog.effects, imported, customizations, scheme)
        : new Set<string>();
      if (run === cardRun.current) setCardUpdates(changedFiles);
      const files = await buildCardFiles(
        targets,
        camera.id,
        effects,
        plan.modules,
        guideLanguage(language),
        async (covers) => encodeLibrary(await libraryImports(allImported, scheme), covers),
        (received) => {
          if (run === cardRun.current) setCardTask({ kind: 'preparing', received });
        },
        null,
        await leftOutEffects(effects),
        customizations,
        scheme,
      );
      const checkedIds = checked.map((effect) => effect.id);
      const changes = planChanges(
        session.state,
        __GRKIT_VERSION__,
        plan.modules,
        plan.includeEffects
          ? {
              before: [...session.effects.keys()],
              after: checkedIds,
              changed: [...changedFiles],
            }
          : null,
        recipeLibrary.cardChange(session),
        pictureChange(session.state.shutdownPicture, picture),
      );
      const planned =
        session.written && changes.grkit === 'update' ? { ...changes, grkit: 'same' as const } : changes;
      const library = await libraryChanges(
        session,
        files,
        checked,
        [...planned.addEffects, ...planned.updateEffects],
        planned.removeEffects,
      );
      library.add.push(
        ...(await coverLibraryAdds(
          session,
          changedFiles,
          catalog.effects,
          imported,
          library.add,
          scheme,
        )),
      );
      // The recipes of the site replace the recipe file of the camera, which keeps its import
      // record; the library of a ZIP package has no more use.
      if (planned.recipes === 'write' && recipeLibrary.packageRecipes) {
        const text = await writeRecipeFile(recipeLibrary.packageRecipes, family, session.state.recipeText ?? '');
        files.push({ path: RECIPE_FILE, bytes: new TextEncoder().encode(text) });
        library.remove.push(RECIPES_PACKAGE);
      }
      if (planned.shutdown === 'write' && picture instanceof Uint8Array) {
        files.push({ path: SHUTDOWN_PICTURE, bytes: picture });
      } else if (planned.shutdown === 'remove') {
        library.remove.push(SHUTDOWN_PICTURE);
      }
      writing = true;
      await applyChanges(session.root, session.state, files, library, ({ written, total }) => {
        if (run !== cardRun.current) return;
        setCardTask(written < total ? { kind: 'writing', written, total } : { kind: 'finishing' });
      });
      const next = await openSession(session.root, [...catalog.effects, ...imported], family);
      if (run !== cardRun.current) return;
      const written = { ...next, written: true };
      setCard(written);
      // The card has the picture now, or no picture.
      setPicture(null);
      await refreshCardUpdates(written);
      setApplyMessage({
        tone: 'ok',
        // The camera steps after the write: the MENU step for a first install and for SD scripts
        // that were off, then GRK in ADJ.
        lines: [
          t.cardDone,
          t.cardStepInsert,
          ...(planned.grkit === 'install' ? [t.cardDoneFirst] : planned.scriptsOn ? [t.cardEnable] : []),
          t.steps[3]!.join(''),
        ],
      });
      trackCardWrite(
        camera,
        plan,
        plan.includeEffects ? checked.length : 0,
        language,
        planned.grkit === 'same' ? 'change' : planned.grkit,
      );
    } catch (error) {
      console.error(error);
      if (run === cardRun.current) {
        // Before the write, an error of the File System Access API is the card's, and another
        // error is the package's. During the write, each error is the card's.
        const problem = !writing && !(error instanceof DOMException) ? packageProblem(error) : null;
        if (problem) trackDownloadError(camera, 'card', appBrowser, error);
        setApplyMessage({
          tone: 'error',
          lines: problem ? [packageErrorText(problem, t, true)] : cardErrorLines(error, t, writing),
        });
      }
    } finally {
      if (run === cardRun.current) setCardTask({ kind: 'idle' });
    }
  }

  async function download() {
    if (!targets || plan.visible.length === 0) {
      return;
    }
    buildRun.current += 1;
    const run = buildRun.current;
    setBuild({ state: 'building', received: 0, retrying: false });
    try {
      const effects = await packageEffects();
      const recipes = await recipeLibrary.packageBytes();
      const blob = await buildPackage(
        targets,
        camera.id,
        effects,
        plan.modules,
        guideLanguage(language),
        async (covers) => encodeLibrary(await libraryImports(allImported, scheme), covers),
        (received, retrying) => {
          if (run === buildRun.current) setBuild({ state: 'building', received, retrying });
        },
        recipes,
        await leftOutEffects(effects),
        customizations,
        scheme,
      );
      if (run === buildRun.current) {
        save(blob, packageFilename(__GRKIT_VERSION__, camera.name, new Date()));
        trackDownload(camera, plan, effects.length, language);
        setBuild({ state: 'ready' });
      }
    } catch (error) {
      console.error(error);
      if (run === buildRun.current) {
        trackDownloadError(camera, 'zip', appBrowser, error);
        setBuild({ state: 'failed', problem: packageProblem(error) });
      }
    }
  }

  // The camera steps end with the wait after power-on: a camera with fast-boot releases points to
  // the fast-boot firmware there.
  const fastbootHint = camera.fastboot ? <FastbootHint text={t.fastbootHint} href={fastbootPath(language)} /> : null;
  // Under the install modes, or first in the camera section where the modes are not shown.
  const installHint = <VideoHint text={t.installVideo} item={installGuide(language)} />;

  // After a download or a card write: the problem report, which the install may need, and feature
  // ideas, in one row. Photo sharing and the donation wait for the footer.
  const packageLinks = (
    <ul className="package-links">
      <li>
        <a className="button small" href={SUPPORT_FORM}>
          {t.reportProblem}
        </a>
      </li>
      <li>
        <a className="button small" href={FEATURE_BOARD}>
          {t.suggestFeature}
        </a>
      </li>
    </ul>
  );
  // The apps, as the last row of the download or card section once GRKit is on its way to the
  // camera: the GRKit app on every device, since it manages the GRKit that was just installed,
  // and GR Snap on a computer, as the phone bar shows it there.
  const packageApps = (
    <div className="package-apps">
      <a className="package-app" href={pagePath(language, 'app')}>
        <img src="/app-icon.svg" alt="" width="48" height="48" />
        <span>
          <strong>{t.grkitAppName}</strong> <small>iPhone · Android</small>
          <br />
          {t.grkitAppNote}
        </span>
      </a>
      {onComputer && (
        <a className="package-app" href={grSnapUrl(language, 'card-done')}>
          <img src="/gr-snap.png" alt="" width="48" height="48" />
          <span>
            <strong>GR Snap</strong> <small>{t.appPromoMaker}</small>
            <br />
            {t.grSnapNote}
          </span>
        </a>
      )}
    </div>
  );

  return (
    <>
      {(appBrowser || cardHintKind) && (
        <div className="browser-banner" role="note">
          {appBrowser ? t.appBrowser : cardHintKind === 'computer' ? t.cardComputer : t.cardBrowser}
          {/* A phone cannot write the card: the link takes the installer to a computer. */}
          {!appBrowser && cardHintKind === 'computer' && (
            <CopyLink strings={t} path={installPath(language)} />
          )}
        </div>
      )}
    <div className="page">
      <Masthead strings={t} language={language} page="install" onLanguage={chooseLanguage} />
      {/* The title of the installer, where the install links of the home page go. */}
      <h1 className="install-title" id="install">
        {t.landing.install}
      </h1>

      <main>
        {canWriteCards() && (
          <StartSection
            strings={t}
            mode={mode}
            onMode={chooseMode}
            session={card}
            cardCamera={cardCamera}
          onCamera={(next) => chooseCamera(next.key)}
          otherCamera={
              !!card && !!support && cardBuilds(card.state).some((build) => !support.targets.includes(build))
            }
            busy={cardTask.kind !== 'idle'}
            reading={cardTask.kind === 'reading'}
            message={connectMessage}
            lastCard={lastCard?.name ?? null}
            onConnect={connectCard}
            onReconnect={reconnectCard}
            onDisconnect={disconnectCard}
            guide={installHint}
            zip={packageOpen}
            next={
              card && (
                <ErrorBoundary resetKey={String(catalogAttempt)} fallback={null}>
                  <Suspense fallback={null}>
                    <CardNext
                      strings={t}
                      session={card}
                      selection={selection}
                      imported={imported}
                      cardEffects={cardExtra}
                      changes={cardChanges}
                    />
                  </Suspense>
                </ErrorBoundary>
              )
            }
          />
        )}

        {!cardCamera && (
          <section className="section" aria-labelledby="camera-label">
            <h2 id="camera-label" ref={scrollToAnchor}>{t.camera}</h2>
            <div className="section-body">
              {/* Without the mode section, the ZIP is the only mode, and this is the first section. */}
              {!canWriteCards() && installHint}
              {!canWriteCards() && packageOpen}
              <div role="radiogroup" aria-labelledby="camera-label" className="cameras">
                {CAMERAS.map((item) => (
                  <label key={item.key} className="camera">
                    <input
                      type="radio"
                      name="camera"
                      checked={item.key === camera.key}
                      disabled={!item.support || (!!lockedCameras && !lockedCameras.includes(item))}
                      onChange={() => chooseCamera(item.key)}
                    />
                    <span className="camera-text">
                      <span className="camera-name">{item.name}</span>
                      {item.support && (
                        <span className="camera-firmware">
                          {t.firmware} {item.support.firmware}
                        </span>
                      )}
                      {/* A badge marks only a camera that GRKit does not support yet. */}
                      {!item.support && (
                        <span className="camera-status">
                          <span className="badge">{t.planned}</span>
                        </span>
                      )}
                      {item.support?.noEffects && <span className="camera-firmware">{t.noEffects}</span>}
                    </span>
                  </label>
                ))}
              </div>
              <p className="note">{t.firmwareNote}</p>
            </div>
          </section>
        )}

        <section className="section" aria-labelledby="modules-label">
          <h2 id="modules-label" ref={scrollToAnchor}>{t.modules}</h2>
          <div className="section-body">
            <p className="note">{t.modulesNote}</p>
            <div role="group" aria-labelledby="modules-label" className="modules">
              {MODULES.filter((module) => available.includes(module.key)).map((module) => (
                <label key={module.key} className="module">
                  <input
                    type="checkbox"
                    checked={enabled.has(module.key)}
                    onChange={() => toggleModule(module.key)}
                  />
                  <span className="module-text">
                    <span className="module-name">
                      {t.moduleNames[module.key]}
                      {active && active.state.install !== 'none' && (
                        <ChangeBadge
                          on={cardModules(active.state).includes(module.id)}
                          checked={plan.modules.includes(module.id)}
                          strings={t}
                        />
                      )}
                    </span>
                    <span className="module-description">
                      {t.modulesText[module.key]}
                    </span>
                    {module.key === 'filmLook' &&
                      enabled.has('filmLook') &&
                      selection?.size === 0 && (
                        <span className="module-warning">{t.filmLookEmpty}</span>
                      )}
                  </span>
                </label>
              ))}
            </div>
          </div>
        </section>

        <section className="section" aria-labelledby="effects-label" ref={prefetchInView}>
          <h2 id="effects-label" ref={scrollToAnchor}>{t.effects}</h2>
          {!available.includes('filmLook') ? (
            <p className="status section-body">{t.effectsUnavailable(camera.name)}</p>
          ) : plan.includeEffects ? (
            <ErrorBoundary
              resetKey={String(catalogAttempt)}
              fallback={
                <div className="section-body load-error">
                  <p className="status error">{t.loadError}</p>
                  <button
                    type="button"
                    className="button small"
                    onClick={() => {
                      retryCatalogs();
                      setCatalogAttempt((attempt) => attempt + 1);
                    }}
                  >
                    {t.retryLoad}
                  </button>
                </div>
              }
            >
              <Suspense fallback={<p className="status section-body">{t.loading}</p>}>
                <EffectsSection
                  strings={t}
                  language={language}
                  selection={selection}
                  onSelectionChange={changeSelection}
                  imported={imported}
                  onImport={addImported}
                  onRemove={removeImported}
                  onEdit={editImported}
                  nativeLooks={nativeLooksFor(camera.key)}
                  cardEffects={active ? cardExtra : []}
                  onCard={active && active.state.install !== 'none' ? new Set(active.effects.keys()) : null}
                  changedOnCard={active ? cardUpdates : undefined}
                  customizations={customizations}
                  scheme={scheme}
                  onScheme={changeScheme}
                  onCustomize={customize}
                  onCustomizations={changeCustomizations}
                  family={family}
                  recipes={recipeLibrary.library}
                  onAddRecipe={(recipe) =>
                    recipeLibrary.change(cameraOrder([...recipeLibrary.library, recipe]))
                  }
                />
              </Suspense>
            </ErrorBoundary>
          ) : (
            <p className="status section-body">{t.effectsOff}</p>
          )}
        </section>

        {available.includes('recipes') && enabled.has('recipes') && (
          <section className="section" aria-labelledby="recipes-label">
            <h2 id="recipes-label" ref={scrollToAnchor}>{t.moduleNames.recipes}</h2>
            <ErrorBoundary
              resetKey={String(catalogAttempt)}
              fallback={<p className="status error section-body">{t.loadError}</p>}
            >
              <Suspense fallback={<p className="status section-body">{t.loading}</p>}>
                <RecipesWithEffects
                  strings={t}
                  language={language}
                  family={family}
                  library={recipeLibrary.library}
                  onChange={recipeLibrary.change}
                  cardRecipes={recipeLibrary.cardChoice}
                  onCardChoice={recipeLibrary.chooseCard}
                  selection={selection}
                  filmLook={plan.includeEffects}
                  onSelectionChange={changeSelection}
                  others={[...imported, ...(active?.extra ?? [])]}
                  grainModule={plan.modules.includes('GRAIN')}
                  glowModule={plan.modules.includes('GLOW')}
                  borderModule={plan.modules.includes('BORDER')}
                />
              </Suspense>
            </ErrorBoundary>
          </section>
        )}

        <section className="section" aria-labelledby="shutdown-label">
          <h2 id="shutdown-label" ref={scrollToAnchor}>{t.shutdown.title}</h2>
          <ShutdownSection
            strings={t}
            toCard={mode === 'card' && !!card}
            onCard={mode === 'card' ? (card?.state.shutdownPicture ?? null) : null}
            choice={picture}
            onChoice={setPicture}
            firmware={support?.firmware ?? ''}
          />
        </section>

        <section className="section" aria-labelledby="package-label">
          <h2 id="package-label" ref={scrollToAnchor}>{mode === 'card' ? t.install : t.package}</h2>
          {mode === 'card' && !card ? (
            <div className="section-body card">
              <div className="card-actions">
                <button
                  type="button"
                  className="download"
                  disabled={cardTask.kind !== 'idle'}
                  onClick={lastCard ? reconnectCard : connectCard}
                >
                  {lastCard ? t.cardReconnect(lastCard.name) : t.cardConnect}
                </button>
              </div>
              <p className="note">{t.cardConnectNext}</p>
            </div>
          ) : mode === 'card' && card ? (
            <div className="section-body">
              <ErrorBoundary resetKey={String(catalogAttempt)} fallback={<p className="status error">{t.loadError}</p>}>
                <Suspense fallback={<p className="status">{t.loading}</p>}>
                  <CardChangesSection
                    strings={t}
                    session={card}
                    selection={selection}
                    imported={imported}
                    cardEffects={cardExtra}
                    customizations={customizations}
                    changes={cardChanges}
                    modules={MODULES.filter((module) => plan.visible.includes(module.key)).map(
                      (module) => t.moduleNames[module.key],
                    )}
                    canWrite={!!targets && plan.visible.length > 0}
                    busy={cardTask.kind !== 'idle'}
                    task={taskArea === 'apply' ? cardTask : IDLE}
                    message={applyMessage}
                    onApply={applyCard}
                    links={packageLinks}
                    hint={fastbootHint}
                    termsUrl={guideUrl('TERMS', language)}
                    camera={camera.name}
                    firmware={support?.firmware ?? '—'}
                    recipes={recipeLibrary.changeLine(card, language, t.moduleNames.recipes)}
                    shutdown={t.shutdown.title}
                  />
                </Suspense>
              </ErrorBoundary>
              {plan.visible.length === 0 && <p className="status error">{t.noModules}</p>}
              {applyMessage?.tone === 'ok' && cardTask.kind === 'idle' && packageApps}
            </div>
          ) : (
          <div className="package">
              <dl>
                <dt>{t.camera}</dt>
                <dd>{camera.name}</dd>
                <dt>{t.firmware}</dt>
                <dd>{support?.firmware ?? '—'}</dd>
                <dt>{t.effectCount}</dt>
                <dd>
                  {plan.includeEffects ? (
                    <ErrorBoundary resetKey={String(catalogAttempt)} fallback="—">
                      <Suspense fallback="—">
                        <CheckedCount
                          selection={selection}
                          others={[...imported, ...(active ? cardExtra : [])].map((effect) => effect.id)}
                        />
                      </Suspense>
                    </ErrorBoundary>
                  ) : (
                    0
                  )}
                </dd>
                <dt>{t.modules}</dt>
                <dd>
                  {plan.visible.length > 0
                    ? MODULES.filter((module) => plan.visible.includes(module.key))
                        .map((module) => t.moduleNames[module.key])
                        .join(t.listSeparator)
                    : '—'}
                </dd>
              </dl>
              <div className="package-action">
                <button
                  type="button"
                  className="download"
                  disabled={!targets || plan.visible.length === 0 || build.state === 'building'}
                  aria-busy={build.state === 'building'}
                  onClick={download}
                  onPointerEnter={prefetch}
                  onFocus={prefetch}
                >
                  {t.download}
                </button>
                {/* When the package is ready, the terms line starts with the ready status. */}
                {build.state !== 'ready' && <TermsNote text={t.termsNote} href={guideUrl('TERMS', language)} />}
                <div aria-live="polite">
                  {plan.visible.length === 0 && <p className="status error">{t.noModules}</p>}
                  {build.state === 'building' && (
                    <p className="status">
                      {build.retrying
                        ? t.retrying
                        : build.received > 0
                          ? t.downloading(megabytes(build.received))
                          : t.building}
                    </p>
                  )}
                  {build.state === 'ready' && (
                    <TermsNote text={t.termsNoteReady} href={guideUrl('TERMS', language)} lead={t.ready} />
                  )}
                  {build.state === 'failed' && (
                    <p className="status error">{packageErrorText(build.problem, t, false)}</p>
                  )}
                </div>
                {build.state === 'ready' && packageLinks}
              </div>
              {build.state === 'ready' && packageApps}
            </div>
          )}
        </section>

        {mode === 'zip' && (
          <section className="section" aria-labelledby="install-label">
            <h2 id="install-label" ref={scrollToAnchor}>{t.install}</h2>
            <ol className="steps">
              {t.steps.map((parts, index) => (
                <li key={index}>
                  <RichText
                    parts={parts.map((part) =>
                      part === MODESET_TOKEN ? `\`${support?.modeset ?? ''}` : part,
                    )}
                  />
                  {index === 3 && fastbootHint}
                </li>
              ))}
            </ol>
          </section>
        )}

        {showUninstall && (
          <UninstallSection title={t.remove}>
            <CardUninstall
              strings={t}
              session={card!}
              busy={cardTask.kind !== 'idle'}
              task={taskArea === 'remove' ? cardTask : IDLE}
              message={removeMessage}
              onUninstall={uninstallCard}
              onScriptsOff={scriptsOffCard}
              onCleanModeset={cleanModeset}
            />
          </UninstallSection>
        )}

        {mode === 'zip' && (
          <section className="section" aria-labelledby="update-label">
            <h2 id="update-label" ref={scrollToAnchor}>{t.update}</h2>
            <ol className="steps">
              {t.updateSteps.map((parts, index) => (
                <li key={index}>
                  <RichText parts={parts} />
                </li>
              ))}
            </ol>
          </section>
        )}

        {mode === 'zip' && (
          <section className="section" aria-labelledby="remove-label">
            <h2 id="remove-label" ref={scrollToAnchor}>{t.remove}</h2>
            <div className="section-body">
              <ol className="steps">
                {t.removeSteps.map((parts, index) => (
                  <li key={index}>
                    <RichText
                      parts={parts.map((part) =>
                        part === MODESET_TOKEN ? `\`${support?.modeset ?? ''}` : part,
                      )}
                    />
                  </li>
                ))}
              </ol>
              <div className="package-action">
                <button
                  type="button"
                  className="download secondary"
                  disabled={!support || scriptsOff === 'building'}
                  aria-busy={scriptsOff === 'building'}
                  onClick={downloadScriptsOff}
                >
                  {t.scriptsOff}
                </button>
                <div aria-live="polite">
                  {scriptsOff === 'failed' && <p className="status error">{t.scriptsOffError}</p>}
                </div>
              </div>
            </div>
          </section>
        )}

        <section className="section" aria-labelledby="faq-label">
          <h2 id="faq-label" ref={scrollToAnchor}>{t.faqTitle}</h2>
          <div className="section-body faq">
            {t.faq.map((item) => (
              <details key={item.q}>
                <summary>{item.q}</summary>
                <p>
                  <RichText parts={item.a} link={fastbootPath(language)} />
                </p>
              </details>
            ))}
          </div>
        </section>
      </main>

      <Footer strings={t} language={language} />
    </div>
    </>
  );
}

const errorName = (error: unknown) => (error as { name?: string } | null)?.name;

/**
 * The lines of a failed card task. `partial` tells that the task wrote GRKit files, so the card may
 * hold a part of them and should not go into the camera yet.
 */
function cardErrorLines(error: unknown, t: Strings, partial: boolean): string[] {
  switch (errorName(error)) {
    case 'NoModificationAllowedError':
      return [t.cardLocked];
    case 'NotAllowedError':
    case 'SecurityError':
      return [t.cardPermission];
  }
  const reason =
    errorName(error) === 'QuotaExceededError'
      ? t.cardFull
      : errorName(error) === 'NotFoundError'
        ? t.cardGone
        : t.cardWriteError;
  return [reason, partial ? t.cardPartial : t.cardTryAgain];
}

/** The build when there is exactly one, else null. */
const oneBuild = (builds: readonly string[]) => (builds.length === 1 ? builds[0]! : null);

const MODE_KEY = 'grkit.installMode';

/** The storage of this site, or null when the browser blocks it. */
function browserStorage(): Storage | null {
  try {
    return localStorage;
  } catch {
    return null;
  }
}

/** The card mode where the browser can write to a card, unless the user chose the ZIP before. */
function initialMode(): InstallMode {
  if (!canWriteCards()) return 'zip';
  try {
    return localStorage.getItem(MODE_KEY) === 'zip' ? 'zip' : 'card';
  } catch {
    return 'card';
  }
}

function saveMode(mode: InstallMode) {
  try {
    localStorage.setItem(MODE_KEY, mode);
  } catch {
    // The choice is a convenience. Without storage, the page asks again next time.
  }
}

const IDLE: CardTask = { kind: 'idle' };

interface ChangesSectionProps {
  strings: Strings;
  session: CardSession;
  selection: Selection;
  imported: readonly ImportedEffect[];
  cardEffects: readonly CardEffect[];
  /** The custom names of site film looks, which the changes show. */
  customizations: Customizations;
  changes: (session: CardSession, checked: readonly string[]) => CardChanges;
  modules: readonly string[];
  recipes: { label: string; text: string } | null;
  /** The label of the change of the shutdown picture. */
  shutdown: string;
  canWrite: boolean;
  busy: boolean;
  task: CardTask;
  message: CardMessage;
  onApply: () => void;
  links: ReactNode;
  hint?: ReactNode;
  termsUrl: string;
  camera: string;
  firmware: string;
}

/** The checked effect IDs of `selection`. Before the first change, it needs the catalog. */
function useChecked(selection: Selection, others: readonly { id: string }[]) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  return {
    catalog,
    checked: resolveSelection(
      selection,
      catalog.effects.map((effect) => effect.id),
      others.map((effect) => effect.id),
    ),
  };
}

/**
 * The next step after a card connects: what a write would do, with a link down to the changes
 * and the write button, so a returning user does not scroll past every section to find them.
 */
function CardNext({
  strings: t,
  session,
  selection,
  imported,
  cardEffects,
  changes,
}: Pick<ChangesSectionProps, 'strings' | 'session' | 'selection' | 'imported' | 'cardEffects' | 'changes'>) {
  const { checked } = useChecked(selection, [...imported, ...cardEffects]);
  const next = changes(session, [...checked]);
  const count =
    next.addModules.length +
    next.removeModules.length +
    next.addEffects.length +
    next.removeEffects.length +
    next.updateEffects.length +
    (next.scriptsOn ? 1 : 0) +
    (next.shutdown === 'same' ? 0 : 1) +
    (next.cleanLegacy ? 1 : 0);
  const lines =
    next.grkit === 'install'
      ? [t.cardNextInstall(__GRKIT_VERSION__)]
      : [
          ...(next.grkit === 'update' ? [t.cardNextUpdate(__GRKIT_VERSION__)] : []),
          ...(count > 0 ? [t.cardNextChanges(count)] : []),
        ];
  if (lines.length === 0) return <p className="status">{t.cardNextNone}</p>;
  return (
    <p className="status">
      {sentences(...lines)} <a href="#package-label">{t.cardNextReview}</a>
    </p>
  );
}

/** The changes from the card to the selection. Before the first change, it needs the catalog. */
function CardChangesSection({
  strings: t,
  session,
  selection,
  imported,
  cardEffects,
  customizations,
  changes,
  ...rest
}: ChangesSectionProps) {
  const { catalog, checked } = useChecked(selection, [...imported, ...cardEffects]);
  const effects = [...withCustomNames(catalog.effects, customizations), ...imported, ...cardEffects];
  const effectName = (id: string) => effects.find((effect) => effect.id === id)?.name ?? id;
  const moduleName = (id: string) => {
    const module = MODULES.find((item) => item.id === id);
    return module ? t.moduleNames[module.key] : id;
  };
  return (
    <CardChangesView
      strings={t}
      session={session}
      changes={changes(session, [...checked])}
      version={__GRKIT_VERSION__}
      releaseUrl={RELEASE_URL}
      effectCount={checked.size}
      moduleName={moduleName}
      effectName={effectName}
      {...rest}
    />
  );
}

/**
 * The Recipes section with the names of the effects and the effects of the package: the checked
 * ones. Before the first change, it needs the catalog. A preset adds its effect to the checked
 * ones while there is room.
 */
function RecipesWithEffects({
  selection,
  others,
  filmLook,
  onSelectionChange,
  ...rest
}: Omit<Parameters<typeof RecipesSection>[0], 'effectNames' | 'packageEffects' | 'onAddPreset'> & {
  selection: Selection;
  others: readonly { id: string; name: string }[];
  /** The package has Film Look, so it holds the checked effects. */
  filmLook: boolean;
  onSelectionChange: (selection: Set<string>) => void;
}) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  const all = [...catalog.effects, ...others];
  const checked = resolveSelection(
    selection,
    catalog.effects.map((effect) => effect.id),
    others.map((effect) => effect.id),
  );
  const effectNames = new Map(all.map((effect) => [effectCode(effect.id), effect.name]));
  const packageEffects = new Set(
    filmLook ? all.filter((effect) => checked.has(effect.id)).map((effect) => effectCode(effect.id)) : [],
  );
  function addPreset(recipe: Recipe, effect: string | null) {
    rest.onChange(withPreset(rest.library, recipe));
    if (filmLook && effect && !checked.has(effect) && checked.size < MAX_EFFECTS) {
      onSelectionChange(new Set([...checked, effect]));
    }
  }
  return (
    <RecipesSection {...rest} effectNames={effectNames} packageEffects={packageEffects} onAddPreset={addPreset} />
  );
}

/** The number of checked effects. Before the first change, it needs the catalog. */
function CheckedCount({ selection, others }: { selection: Selection; others: readonly string[] }) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  return resolveSelection(
    selection,
    catalog.effects.map((effect) => effect.id),
    others,
  ).size;
}
