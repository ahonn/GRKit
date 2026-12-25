import { Suspense, useCallback, useState } from 'react';
import { trackScriptsOff } from './analytics';
import { suggestOwnBrowser } from './browser';
import { cardBuilds, cardModules, type CardDirectory } from './card';
import { canWriteCards, isMobileDevice, suggestCardHint, type DeviceNavigator } from './device';
import { extraCardEffects, openSession, type CardSession } from './cardSession';
import { withCustomization } from './customCovers';
import {
  cameraForCard,
  CAMERAS,
  camerasForCard,
  firmwareForTarget,
  MODESET_TOKEN,
  PREVIEW_TARGET,
  type Camera,
} from './cameras';
import { loadCatalog, retryCatalogs, type ImportedEffect } from './catalog';
import { CardUninstall, StartSection, UninstallSection, type CardTask } from './components/CardPanel';
import { ChangeBadge, EffectsSection } from './components/EffectsSection';
import { CopyLink } from './components/CopyLink';
import { PackageOpen, type PackageStatus } from './components/PackageOpen';
import { ShutdownSection } from './components/ShutdownSection';
import { ErrorBoundary } from './components/ErrorBoundary';
import { FastbootHint } from './components/FastbootHint';
import { VideoHint } from './components/VideoHint';
import { RichText } from './components/RichText';
import { FEATURE_BOARD, Footer, Masthead, SUPPORT_FORM } from './components/SiteChrome';
import { TermsNote } from './components/TermsNote';
import { grSnapUrl, guideUrl } from './links';
import { fastbootPath, installPath, pagePath } from './languagePage';
import { loadFonts } from './fonts';
import { importsForCamera, NATIVE_LOOKS, nativeLooksFor, selectionForCamera } from './import/native';
import { deleteImport, saveImport, updateImport } from './import/store';
import { applyLanguage, guideLanguage, STRINGS, type Language } from './i18n';
import { MODULES, planModules } from './modules';
import { buildScriptsOff, prefetchPackage, save } from './package';
import { packageCard } from './packageCard';
import { type CoverScheme, type Customization, type Customizations } from './packageCovers';
import { useRecipeLibrary } from './recipeLibrary';
import { familyOf, cameraOrder } from './recipes';
import { installGuide } from './resources';
import { adoptImports } from './install/imports';
import { useInstallSelection } from './install/useInstallSelection';
import { useCardSession } from './install/useCardSession';
import { usePackageBuild, packageErrorText } from './install/usePackageBuild';
import { browserStorage } from './install/storage';
import { CardNext, CardChangesSection, RecipesWithEffects, CheckedCount } from './install/InstallSections';

/** Megabytes with one decimal, as the progress text shows them. */
const megabytes = (bytes: number) => (bytes / 1_000_000).toFixed(1);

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

/** The installer of a language: the card or the ZIP, the camera, the modules, the film looks, and the steps. */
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
  const { build, invalidate, download: downloadZip } = usePackageBuild();
  const {
    cameraKey, setCameraKey, selection, keepSelection, changeSelection,
    enabled, setEnabled, toggleModule, allImported, setImported,
    customizations, keepCustomizations, scheme, keepScheme,
  } = useInstallSelection(initialImports, resetBuild);
  // A retry of a failed catalog request clears the error boundaries that use the catalog.
  const [catalogAttempt, setCatalogAttempt] = useState(0);
  const [packageStatus, setPackageStatus] = useState<PackageStatus>({ state: 'idle' });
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
  // Before the first change, every catalog effect is checked, so the count is not 0.
  const plan = planModules(enabled, selection?.size ?? 1, available);
  const family = familyOf(camera.key);
  const recipeLibrary = useRecipeLibrary({
    family,
    inPackage: plan.modules.includes('RECIPES'),
    storage: browserStorage,
    onChange: resetBuild,
  });

  const importLibrary = { allImported, customizations, scheme, keepCustomizations, keepScheme, setImported };

  const {
    card, lastCard, cardTask, taskArea, connectMessage, applyMessage, removeMessage,
    mode, chooseMode, connectCard, reconnectCard, disconnectCard,
    uninstallCard, scriptsOffCard, cleanModeset, cardChanges, applyCard,
    picture, setPicture, cardUpdates, refreshCardUpdates, readCardRecipes, clearApplyMessage,
  } = useCardSession({
    initialCard, camera, language, appBrowser, plan, imported, importLibrary,
    recipeLibrary, resetBuild, adoptCard, packageInput,
  });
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
    invalidate();
    clearApplyMessage();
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

  /** Keeps `customs` as the customizations of site film looks after a change by the user. */
  function changeCustomizations(customs: Customizations) {
    keepCustomizations(customs);
    resetBuild();
    void refreshCardUpdates(card, { customs });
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

  function packageInput(targets: readonly string[]) {
    return { targets, camera, plan, language, selection, imported, cardExtra, allImported, customizations, scheme };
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
      const { added } = await adoptImports(importLibrary, root, session, file.name, catalog, true);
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

  function download() {
    if (targets && plan.visible.length) return downloadZip(packageInput(targets), recipeLibrary, appBrowser);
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
      {/* The card is written on a computer and the app goes on the phone: the code takes it there. */}
      {onComputer && (
        <p className="package-app-scan">
          <img src={`/qr/app-${language.toLowerCase()}.svg`} alt="" width="96" height="96" />
          {t.grkitAppScan}
        </p>
      )}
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

/** The build when there is exactly one, else null. */
const oneBuild = (builds: readonly string[]) => (builds.length === 1 ? builds[0]! : null);

const IDLE: CardTask = { kind: 'idle' };
