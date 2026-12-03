import { Suspense, use, useState, useSyncExternalStore } from 'react';
import { trackShare } from '../analytics';
import { catalogResource, effectUrl, loadCatalog, type CatalogEffect, type Cover } from '../catalog';
import { loadFonts } from '../fonts';
import { PRESETS } from '../generated/recipes';
import { PREVIEW_TARGET } from '../generated/site';
import { Picture, PRESET_PICTURES } from '../pictures';
import { applyLanguage, STRINGS, type Language, type Strings } from '../i18n';
import { effectCode } from '../import/names';
import { installPath, pagePath, type SharePage as Page } from '../languagePage';
import { nativeLook, NATIVE_LOOKS } from '../packageCovers';
import { DEFAULT_SAMPLE } from '../preview/samples';
import { RECIPE_STRINGS } from '../recipeStrings';
import { automaticName, LIBRARY_MAX, presetOf, type Family } from '../recipes';
import {
  addShared,
  appLink,
  browserShareStore,
  lookSource,
  openShare,
  sharedEffect,
  type Shared,
  type ShareAdded,
  type SharedLook,
} from '../share';
import { EffectIcon } from './EffectIcon';
import { PreviewFrame } from './EffectsSection';
import { ErrorBoundary } from './ErrorBoundary';
import { lookName, RecipeSettings } from './RecipesSection';
import { Footer, Masthead, SUPPORT_FORM } from './SiteChrome';

/** The camera line of a recipe as the camera names it. A recipe applies only on its own line. */
const CAMERA_LINES: Readonly<Record<Family, string>> = {
  gr3: 'GR III / GR IIIx',
  gr4: 'GR IV',
  gr4Monochrome: 'GR IV Monochrome',
};

function subscribeHash(change: () => void): () => void {
  addEventListener('hashchange', change);
  return () => removeEventListener('hashchange', change);
}

/** WeChat opens no `grkit://` link, so the page asks to open it in a browser there. */
const inWeChat = () => typeof navigator !== 'undefined' && /MicroMessenger/i.test(navigator.userAgent);

/** The catalog effects, or none when the catalog does not load: the page then shows less. */
let catalogEffects: Promise<readonly CatalogEffect[]> | undefined;
function shareCatalog(): Promise<readonly CatalogEffect[]> {
  catalogEffects ??= loadCatalog(PREVIEW_TARGET).then(
    (catalog) => catalog.effects,
    () => [],
  );
  return catalogEffects;
}

/**
 * The page of a share link of the GRKit app (`/recipe/` and `/filmlook/` under each language).
 * The link is the fragment of the address, which only the browser reads: the build renders the
 * page without it, and the page reads it after it loads.
 */
export function SharePage({ initialLanguage, page }: { initialLanguage: Language; page: Page }) {
  const [language, setLanguage] = useState(initialLanguage);
  const t = STRINGS[language];
  const hash = useSyncExternalStore(subscribeHash, () => location.hash, () => null);

  function chooseLanguage(next: Language) {
    loadFonts(next);
    applyLanguage(next, page);
    setLanguage(next);
  }

  return (
    <div className="page">
      <Masthead strings={t} language={language} page={page} onLanguage={chooseLanguage} />
      <main>
        <section className="section" aria-labelledby="share-label">
          <h1 id="share-label">{page === 'recipe' ? t.share.recipeTitle : t.share.filmLookTitle}</h1>
          <div className="section-body share">
            {hash === null ? (
              <p className="status">{t.share.reading}</p>
            ) : (
              <ErrorBoundary resetKey={hash} fallback={<p className="status error">{t.share.invalid}</p>}>
                <Suspense fallback={<p className="status">{t.share.reading}</p>}>
                  <ShareContent hash={hash} strings={t} language={language} />
                </Suspense>
              </ErrorBoundary>
            )}
          </div>
        </section>
      </main>
      <Footer strings={t} language={language} />
    </div>
  );
}

interface ContentProps {
  strings: Strings;
  language: Language;
}

function ShareContent({ hash, strings: t, language }: ContentProps & { hash: string }) {
  const state = use(openShare(hash));
  const catalog = use(shareCatalog());
  if (state.status !== 'ready') {
    const text = state.status === 'missing' ? t.share.missing : state.status === 'update' ? t.share.update : t.share.invalid;
    return (
      <>
        <p className="status">{text}</p>
        <p>
          <a href={installPath(language)}>{t.share.installPage}</a>
        </p>
      </>
    );
  }
  const { shared, payload } = state;
  return (
    <>
      {shared.kind === 'recipe' ? (
        <SharedRecipe shared={shared} catalog={catalog} strings={t} language={language} />
      ) : (
        <SharedFilmLook look={shared.look} strings={t} />
      )}
      <ShareActions shared={shared} payload={payload} strings={t} language={language} />
    </>
  );
}

/** The names of the effects by their recipe code: the catalog, the native looks, and the shared Look. */
function effectNames(catalog: readonly CatalogEffect[], look: SharedLook | null): Map<number, string> {
  const names = new Map<number, string>();
  for (const effect of [...catalog, ...NATIVE_LOOKS]) names.set(effectCode(effect.id), effect.name);
  if (look) names.set(effectCode(look.id), look.name);
  return names;
}

/** The cover of the Look of a recipe, or for a native look the picture of a site preset. */
function RecipeCover({ shared, catalog }: { shared: Extract<Shared, { kind: 'recipe' }>; catalog: readonly CatalogEffect[] }) {
  const cover: Cover | undefined =
    shared.look?.cover ??
    (shared.lookId ? (catalog.find((effect) => effect.id === shared.lookId)?.cover ?? nativeLook(shared.lookId)?.cover) : undefined);
  if (cover) return <EffectIcon effect={{ icon: '', cover }} />;
  const preset = presetOf(PRESETS, shared.recipe);
  const picture = preset ? PRESET_PICTURES[preset.id] : undefined;
  return picture ? <Picture className="share-picture" picture={picture.recipe} sizes="128px" alt="" /> : null;
}

function SharedRecipe({
  shared,
  catalog,
  strings: t,
  language,
}: ContentProps & { shared: Extract<Shared, { kind: 'recipe' }>; catalog: readonly CatalogEffect[] }) {
  const { recipe } = shared;
  const names = effectNames(catalog, shared.look);
  const name = recipe.name || automaticName(lookName(recipe, RECIPE_STRINGS[language], language, names), recipe.number);
  return (
    <>
      <div className="share-item">
        <RecipeCover shared={shared} catalog={catalog} />
        <div>
          <p className="share-name">{name}</p>
          <p className="note">{t.share.forCamera(CAMERA_LINES[recipe.family])}</p>
        </div>
      </div>
      <RecipeSettings recipe={recipe} language={language} effectNames={names} />
    </>
  );
}

function SharedFilmLook({ look, strings: t }: { look: SharedLook; strings: Strings }) {
  return (
    <>
      <div className="share-item">
        <EffectIcon effect={{ icon: '', cover: look.cover }} />
        <p className="share-name">{look.name}</p>
      </div>
      {/* Without a preview, the page still shows the Look and its actions. */}
      <ErrorBoundary resetKey={look.id} fallback={null}>
        <Suspense
          fallback={
            <div className="frame" aria-busy="true">
              <span className="frame-placeholder">
                <span className="spinner" aria-hidden="true" />
              </span>
            </div>
          }
        >
          <SharedPreview look={look} strings={t} />
        </Suspense>
      </ErrorBoundary>
    </>
  );
}

/** The sample photo of the site through the shared Look, as the installer previews a film look. */
function SharedPreview({ look, strings: t }: { look: SharedLook; strings: Strings }) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  const effect = use(sharedEffect(look.grf, look.cover));
  return (
    <PreviewFrame
      source={DEFAULT_SAMPLE}
      effect={{
        id: effect.id,
        table: effect.preview,
        baseline: effectUrl(catalog.target, catalog.baseline),
        size: catalog.lutSize,
      }}
      compareLabel={t.compare}
      busy={false}
      status={null}
      originalLabel={t.original}
      originalAlt={t.samplePhoto}
      effectName={look.name}
    />
  );
}

/** What the page says after an add. */
function addedText(t: Strings, added: ShareAdded): string[] {
  const lines: string[] = [];
  if (added.recipe === 'added') lines.push(t.share.addedRecipe);
  else if (added.recipe === 'held') lines.push(t.share.heldRecipe);
  else if (added.recipe === 'full') lines.push(t.share.fullRecipes(LIBRARY_MAX));
  else if (added.look === 'have') lines.push(t.share.haveLook);
  else if (added.look) lines.push(t.share.addedLook);
  if (added.look === 'renamed' && added.lookId) lines.push(t.share.renamed(added.lookId));
  if (added.selectionFull) lines.push(t.share.selectionFull);
  return lines;
}

function ShareActions({ shared, payload, strings: t, language }: ContentProps & { shared: Shared; payload: string }) {
  const [adding, setAdding] = useState(false);
  const [added, setAdded] = useState<ShareAdded | 'error' | null>(null);
  const firmware = shared.kind === 'recipe' && lookSource(shared) === 'firmware' && shared.lookId;

  async function add() {
    setAdding(true);
    try {
      const result = await addShared(shared, browserShareStore());
      setAdded(result);
      if (result.recipe === 'added' || result.look === 'added' || result.look === 'renamed') {
        trackShare('share_added', shared.kind);
      }
    } catch (error) {
      console.warn('The shared link cannot be added.', error);
      setAdded('error');
    } finally {
      setAdding(false);
    }
  }

  const done = added !== null && added !== 'error';
  return (
    <div className="share-actions-group">
      {firmware && (
        <p className="note warning">
          {t.share.unlock(nativeLook(firmware)?.name ?? firmware)}{' '}
          <a href={`${installPath(language)}#effects-label`}>{t.share.installPage}</a>
        </p>
      )}
      {inWeChat() && <p className="note warning">{t.share.wechat}</p>}
      <div className="share-actions">
        <a className="button primary" href={appLink(shared.kind, payload)}>
          {t.share.openApp}
        </a>
        <button type="button" className="button" disabled={adding || done} onClick={add}>
          {adding ? t.share.adding : shared.kind === 'recipe' ? t.share.addRecipe : t.share.addFilmLook}
        </button>
      </div>
      <p className="note">
        {t.share.appNote} <a href={pagePath(language, 'app')}>{t.share.getApp}</a>
      </p>
      <div aria-live="polite">
        {added === 'error' && <p className="status error">{t.share.addError}</p>}
        {done && (
          <>
            {addedText(t, added).map((line) => (
              <p key={line} className="status">
                {line}
              </p>
            ))}
            <p>
              <a href={installPath(language)}>{t.share.installPage}</a>
            </p>
          </>
        )}
      </div>
      <p className="note">
        {/* The support form gets the address of the page, so the owner can find the link. */}
        <a href={`${SUPPORT_FORM}?link=${encodeURIComponent(location.href)}`}>{t.share.report}</a>
      </p>
    </div>
  );
}
