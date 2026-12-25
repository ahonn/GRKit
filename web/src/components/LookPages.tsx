import { useState, type ReactNode } from 'react';
import { Handle, HandleRoot, Item, Provider, Root } from 'react-compare-slider/components';
import { useReactCompareSlider } from 'react-compare-slider/hooks';
import { EFFECT_GROUP_ORDER } from '../effectGroups';
import { loadFonts } from '../fonts';
import { LOOKS } from '../generated/looks';
import { LOOK_SIMILAR } from '../generated/lookSimilar';
import { applyLanguage, showPageText, STRINGS, type Language, type Strings } from '../i18n';
import { LANDING_PHOTOS } from '../landing-data';
import { installPath, pagePath } from '../languagePage';
import { RECIPE_PAGES, type LookSitePage } from '../lookPages';
import { coverOf, LOOK_WIDTH, lookOf, lookPageContent, presetOfPage, recipesOf, type Look } from '../looks';
import { LOOK_STRINGS, lookBasis, lookPageText, presetName } from '../lookStrings';
import { Picture, PRESET_PICTURES, sitePicture, type SitePicture } from '../pictures';
import type { Preset } from '../recipes';
import { RECIPE_STRINGS } from '../recipeStrings';
import { EffectIcon } from './EffectIcon';
import { RecipeSettings } from './RecipesSection';
import { Footer, Masthead } from './SiteChrome';

/** The width of a comparison, and of a picture in the lists (`.look-grid` in styles.css). */
const COMPARISON_SIZES = '(max-width: 900px) 100vw, 800px';
const TILE_SIZES = '(max-width: 560px) 50vw, 300px';

const lookPicture = (slug: Look['slug'] | 'standard') => sitePicture(`looks/${slug}.jpg`, LOOK_WIDTH);

interface ContentProps {
  strings: Strings;
  language: Language;
}

/**
 * The film look and recipe pages: `/looks/` and `/recipes/` list them, and each look and each
 * recipe of `lookPages.ts` has its own page under them.
 */
export function LookPages({ initialLanguage, page }: { initialLanguage: Language; page: LookSitePage }) {
  const [language, setLanguage] = useState(initialLanguage);
  const props = { strings: STRINGS[language], language };
  const content = lookPageContent(page);

  function chooseLanguage(next: Language) {
    loadFonts(next);
    applyLanguage(next, page);
    showPageText(next, lookPageText(next, page));
    setLanguage(next);
  }

  return (
    <div className="page">
      <Masthead strings={props.strings} language={language} page={page} onLanguage={chooseLanguage} />
      <main>
        {content.kind === 'looks' && <LooksIndex {...props} />}
        {content.kind === 'look' && <LookArticle {...props} look={content.look} />}
        {content.kind === 'recipes' && <RecipesIndex {...props} />}
        {content.kind === 'recipe' && <RecipeArticle {...props} preset={content.preset} />}
      </main>
      <Footer strings={props.strings} language={language} />
    </div>
  );
}

function Section({ id, title, first = false, children }: { id: string; title: string; first?: boolean; children: ReactNode }) {
  const Heading = first ? 'h1' : 'h2';
  return (
    <section className="section" aria-labelledby={id}>
      <Heading id={id}>{title}</Heading>
      <div className="section-body">{children}</div>
    </section>
  );
}

function LooksIndex({ strings, language }: ContentProps) {
  const l = LOOK_STRINGS[language];
  return (
    <>
      <Section id="looks-label" title={l.looks.heading} first>
        <p className="look-lead">{l.looks.lead(LOOKS.length)}</p>
        <PageLinks strings={strings} language={language} docs="docs/film-look" docsLabel={l.look.docs} />
      </Section>
      {EFFECT_GROUP_ORDER.map((group) => (
        <Section key={group} id={`looks-${group}`} title={l.groups[group]}>
          <ul className="look-grid">
            {LOOKS.filter((look) => look.group === group).map((look) => (
              <Tile
                key={look.slug}
                href={pagePath(language, `looks/${look.slug}`)}
                picture={lookPicture(look.slug)}
                name={look.name}
                text={strings.lookHints[look.id]}
              />
            ))}
          </ul>
        </Section>
      ))}
      <div className="look-credit">
        <PhotoCredit photo="kitchen" language={language} />
      </div>
    </>
  );
}

function RecipesIndex({ strings, language }: ContentProps) {
  const l = LOOK_STRINGS[language].recipes;
  const r = RECIPE_STRINGS[language];
  return (
    <Section id="recipes-label" title={l.heading} first>
      <p className="look-lead">{l.lead}</p>
      <ul className="look-grid">
        {RECIPE_PAGES.map((id) => {
          const preset = presetOfPage(id);
          const { recipe, photo } = PRESET_PICTURES[id]!;
          return (
            <Tile
              key={id}
              href={pagePath(language, `recipes/${id}`)}
              picture={recipe}
              name={presetName(preset)}
              text={r.presetText[id]}
            >
              {preset.author && <span className="note">{r.by(preset.author)}</span>}
              <PhotoCredit photo={photo} language={language} />
            </Tile>
          );
        })}
      </ul>
      <PageLinks strings={strings} language={language} docs="docs/recipes" docsLabel={l.docs} />
    </Section>
  );
}

function LookArticle({ strings, language, look }: ContentProps & { look: Look }) {
  const l = LOOK_STRINGS[language];
  const t = l.look;
  const recipes = recipesOf(look);
  const speed = look.iso === null ? null : t.speedValue(look.iso, look.ei);
  const film: [string, string | null][] = [
    [t.film, look.film],
    [t.maker, look.maker],
    [t.type, l.groups[look.group]],
    [t.speed, speed],
    [t.basis, lookBasis(language, look)],
  ];
  return (
    <>
      <Section id="look-label" title={t.heading(look.name)} first>
        <p className="look-lead">{strings.lookHints[look.id]}</p>
        <figure className="look-figure">
          <Comparison
            strings={strings}
            before={lookPicture('standard')}
            beforeAlt={`${strings.samplePhoto} — ${strings.original}`}
            after={lookPicture(look.slug)}
            afterAlt={`${strings.samplePhoto} — ${look.name}`}
            tag={look.name}
          />
          <figcaption>
            <PhotoCredit photo="kitchen" language={language} />
          </figcaption>
        </figure>
      </Section>
      <Section id="look-film" title={t.about}>
        <Facts rows={film} />
        <p className="note">{t.disclaimer(look.maker)}</p>
      </Section>
      <Section id="look-follow" title={t.followTitle}>
        <p className="look-text">
          {look.follow && look.iso !== null
            ? t.follow(look.ei ? `EI ${look.ei}` : `ISO ${look.iso}`, look.follow.slide, look.follow.scarlet)
            : t.followNone}
        </p>
      </Section>
      {look.monochrome && (
        <Section id="look-mono" title={t.monoTitle}>
          <p className="look-text">{t.mono}</p>
          <p>
            <a href={pagePath(language, 'docs/partial-color')}>{t.monoLink}</a>
          </p>
        </Section>
      )}
      {recipes.length > 0 && (
        <Section id="look-recipes" title={t.recipes}>
          <ul className="look-grid">
            {recipes.map((preset) => (
              <Tile
                key={preset.id}
                href={pagePath(language, `recipes/${preset.id as (typeof RECIPE_PAGES)[number]}`)}
                picture={PRESET_PICTURES[preset.id]!.recipe}
                name={presetName(preset)}
                text={RECIPE_STRINGS[language].presetText[preset.id]}
              />
            ))}
          </ul>
        </Section>
      )}
      <Section id="look-similar" title={t.similar}>
        <LookStrip looks={LOOK_SIMILAR[look.slug].map(lookOf)} language={language} />
        <p className="note">{t.similarNote}</p>
      </Section>
      <Section id="look-use" title={t.use}>
        <p className="look-text">{t.useText}</p>
        <PageLinks strings={strings} language={language} docs="docs/film-look" docsLabel={t.docs} />
      </Section>
    </>
  );
}

function RecipeArticle({ strings, language, preset }: ContentProps & { preset: Preset }) {
  const l = LOOK_STRINGS[language];
  const r = RECIPE_STRINGS[language];
  const name = presetName(preset);
  const pictures = PRESET_PICTURES[preset.id]!;
  const look = LOOKS.find((item) => item.id === preset.effect);
  const names = new Map(
    preset.recipes.flatMap((recipe) => (look && recipe.look.kind === 'effect' ? [[recipe.look.code, look.name] as const] : [])),
  );
  return (
    <>
      <Section id="recipe-label" title={l.recipe.heading(name)} first>
        <p className="look-lead">{r.presetText[preset.id]}</p>
        <figure className="look-figure">
          <Comparison
            strings={strings}
            before={pictures.original}
            beforeAlt={`${name} — ${r.presetBefore}`}
            after={pictures.recipe}
            afterAlt={`${name} — ${r.presetAfter}`}
            tag={name}
            frame="preset-frame"
          />
          <figcaption>
            <PhotoCredit photo={pictures.photo} language={language} />
          </figcaption>
        </figure>
        {preset.author && preset.source && (
          <p className="look-text">
            {l.recipe.credit(preset.author)}{' '}
            <a href={preset.source} target="_blank" rel="noreferrer">
              {r.original}
            </a>
          </p>
        )}
      </Section>
      {preset.recipes.map((recipe) => (
        <Section
          key={recipe.family}
          id={`recipe-${recipe.family}`}
          title={l.recipe.settings(recipe.family === 'gr3' ? 'GR III / IIIx' : 'GR IV')}
        >
          <RecipeSettings recipe={recipe} language={language} effectNames={names} />
        </Section>
      ))}
      {look && (
        <Section id="recipe-look" title={l.recipe.look}>
          <LookStrip looks={[look]} language={language} />
        </Section>
      )}
      <Section id="recipe-use" title={l.recipe.use}>
        <p className="look-text">{l.recipe.useText}</p>
        <PageLinks strings={strings} language={language} docs="docs/recipes" docsLabel={l.recipes.docs} />
      </Section>
    </>
  );
}

/** Names with values, without the rows that have none. */
function Facts({ rows }: { rows: readonly [string, string | null][] }) {
  return (
    <dl className="recipe-details">
      {rows.map(
        ([label, value]) =>
          value !== null && (
            <div key={label}>
              <dt>{label}</dt>
              <dd>{value}</dd>
            </div>
          ),
      )}
    </dl>
  );
}

function Comparison({
  strings,
  before,
  beforeAlt,
  after,
  afterAlt,
  tag,
  frame = '',
}: {
  strings: Strings;
  before: SitePicture;
  beforeAlt: string;
  after: SitePicture;
  afterAlt: string;
  tag: string;
  frame?: string;
}) {
  const comparison = useReactCompareSlider({ clip: 'itemTwo' });
  return (
    <div className={`frame ${frame}`.trim()}>
      <Provider {...comparison}>
        <Root className="image-comparison">
          <Item item="itemOne">
            <Picture picture={before} sizes={COMPARISON_SIZES} alt={beforeAlt} fetchPriority="high" />
          </Item>
          <Item item="itemTwo" className="comparison-effect">
            <Picture picture={after} sizes={COMPARISON_SIZES} alt={afterAlt} fetchPriority="high" />
          </Item>
          <HandleRoot aria-label={strings.compare}>
            <Handle buttonStyle={{ width: 32, height: 32, gap: '0.2rem' }} />
          </HandleRoot>
        </Root>
      </Provider>
      <span className="tag">{tag}</span>
    </div>
  );
}

function PhotoCredit({ photo, language }: { photo: keyof typeof LANDING_PHOTOS; language: Language }) {
  const { author, license, source } = LANDING_PHOTOS[photo];
  return (
    <a className="note" href={source} target="_blank" rel="noreferrer">
      {RECIPE_STRINGS[language].photo(author, license)}
    </a>
  );
}

/** A page in a list: its picture, its name, and a line about it. `children` can hold links of their own. */
function Tile({
  href,
  picture,
  name,
  text,
  children,
}: {
  href: string;
  picture: SitePicture;
  name: string;
  text: string | undefined;
  children?: ReactNode;
}) {
  return (
    <li>
      <a className="look-tile" href={href}>
        {/* The name follows in the same link, so the picture needs no text. */}
        <Picture picture={picture} sizes={TILE_SIZES} alt="" loading="lazy" />
        <span className="look-tile-name">{name}</span>
      </a>
      <p className="look-tile-text">{text}</p>
      {children}
    </li>
  );
}

function LookStrip({ looks, language }: { looks: readonly Look[]; language: Language }) {
  return (
    <div className="landing-strip">
      {looks.map((look) => (
        <a key={look.slug} className="landing-film look-link" href={pagePath(language, `looks/${look.slug}`)}>
          <EffectIcon effect={{ icon: '', cover: coverOf(look) }} />
          <span>{look.name}</span>
        </a>
      ))}
    </div>
  );
}

function PageLinks({
  strings,
  language,
  docs,
  docsLabel,
}: ContentProps & { docs: 'docs/film-look' | 'docs/recipes'; docsLabel: string }) {
  return (
    <div className="look-actions">
      <a className="download landing-install" href={installPath(language)}>
        {strings.landing.install}
      </a>
      <ul className="app-links">
        <li>
          <a href={pagePath(language, 'app')}>{strings.appPage.title}</a>
        </li>
        <li>
          <a href={pagePath(language, docs)}>{docsLabel}</a>
        </li>
      </ul>
    </div>
  );
}
