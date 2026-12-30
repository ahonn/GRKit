import { useState } from 'react';
import { Handle, HandleRoot, Item, Provider, Root } from 'react-compare-slider/components';
import { useReactCompareSlider } from 'react-compare-slider/hooks';
import { isAndroidDevice, isAppleMobileDevice, type DeviceNavigator } from '../device';
import { appScreenLanguage, sentences, type Language, type Strings } from '../i18n';
import type { DocSlug } from '../docs/pages';
import { DOC_SCREENS, screenUrl } from '../docs/screens';
import { fastbootPath, installPath, pagePath, resourcesPath } from '../languagePage';
import { grSnapUrl, REPOSITORY } from '../links';
import { PRESETS } from '../generated/recipes';
import { RECIPE_STRINGS } from '../recipeStrings';
import { pressFor } from '../resources';
import {
  BUILT_IN_LOOKS,
  CAMERA_SCREENS,
  cropWidth,
  guideLines,
  LANDING_BORDERS,
  LANDING_CROPS,
  LANDING_GUIDES,
  LANDING_HERO,
  LANDING_LOOKS,
  LANDING_PHOTOS,
  LANDING_RATIOS,
  LANDING_SIZES,
  landingPicture,
  shotWidth,
  type LandingGuide,
} from '../landing';
import { Picture, PRESET_PICTURES, prefetchPictures } from '../pictures';
import { EffectIcon } from './EffectIcon';
import { RichText } from './RichText';
import { StoreBadge, type Store } from './StoreBadge';

type Photo = keyof typeof LANDING_PHOTOS;
type Look = (typeof LANDING_LOOKS)[number];

/** The camera screens of the Wireless Transfer section, in the order of `transferCaptions`. */
const TRANSFER_SCREENS = ['transfer-devices', 'transfer-sending'] as const;

interface Props {
  strings: Strings;
  language: Language;
  /** Whether this browser writes to a card. Without it (a phone, a tablet, Safari, Firefox), the
      installer only downloads GRKit.zip. */
  canWrite: boolean;
}

/** The home page: what GRKit does, with a way into the installer. */
export function Landing({ strings, language, canWrite }: Props) {
  const t = strings.landing;
  return (
    <>
      <section className="landing-hero" id={LANDING_HERO} aria-label={t.looks}>
        <div className="landing-copy">
          <h1 className="lead">
            {strings.lead.map((line) => (
              <span key={line} className="lead-line">
                {line}
              </span>
            ))}
          </h1>
          <InstallAction strings={strings} language={language} canWrite={canWrite} />
        </div>
        <Looks strings={strings} language={language} />
      </section>

      <section className="section" aria-labelledby="landing-framing">
        <h2 id="landing-framing">
          <DocLink language={language} doc="composition" hash="framing">{strings.moduleNames.framing}</DocLink>
        </h2>
        <div className="section-body">
          <p className="landing-text">{t.framingText}</p>
          <Framing strings={strings} />
        </div>
      </section>

      <section className="section" aria-labelledby="landing-details">
        <h2 id="landing-details">{t.details}</h2>
        <div className="section-body">
          <div className="landing-details">
            {/* Two to a row, each row one kind: the frame of the photo, the film texture, then the rest. */}
            <CropDetail strings={strings} language={language} />
            <BorderDetail strings={strings} language={language} />
            <GlowDetail strings={strings} language={language} />
            <GrainDetail strings={strings} language={language} />
            <PartialColorDetail strings={strings} language={language} />
            <DateDetail strings={strings} language={language} />
          </div>
          {/* LUT import is not an effect of the photo, so it is a row under the cards. */}
          <LutDetail strings={strings} language={language} />
        </div>
      </section>

      <section className="section" aria-labelledby="landing-recipes">
        <h2 id="landing-recipes">
          <DocLink language={language} doc="recipes">{strings.moduleNames.recipes}</DocLink>
        </h2>
        <div className="section-body">
          <p className="landing-text">{t.recipesText}</p>
          <Recipes strings={strings} language={language} />
        </div>
      </section>

      <section className="section" aria-labelledby="landing-transfer">
        <h2 id="landing-transfer">
          <DocLink language={language} doc="wireless-transfer">{strings.moduleNames.wirelessTransfer}</DocLink>
        </h2>
        <div className="section-body">
          <p className="landing-text">{t.transferText}</p>
          <p className="note">
            {t.transferPhone[0]}
            <a href={grSnapUrl(language, 'home-transfer')}>GR Snap</a>
            {t.transferPhone[1]}
          </p>
          <div className="landing-screens">
            {TRANSFER_SCREENS.map((screen, index) => (
              <figure key={screen}>
                <img src={screenUrl(screen, language)} alt={DOC_SCREENS[screen].alt[language]} width="720" height="480" loading="lazy" />
                <figcaption>{t.transferCaptions[index]}</figcaption>
              </figure>
            ))}
          </div>
        </div>
      </section>

      <section className="section" aria-labelledby="landing-camera">
        <h2 id="landing-camera">{t.inCamera}</h2>
        <div className="section-body">
          <div className="landing-screens">
            <figure>
              <img src={CAMERA_SCREENS[language].adj} alt={t.adjCaption} width="720" height="480" loading="lazy" />
              <figcaption>{t.adjCaption}</figcaption>
            </figure>
            <figure>
              <img src={CAMERA_SCREENS[language].menu} alt={t.menuCaption} width="720" height="480" loading="lazy" />
              <figcaption>{t.menuCaption}</figcaption>
            </figure>
          </div>
        </div>
      </section>

      <section className="section" aria-labelledby="landing-app">
        <h2 id="landing-app">
          <a className="doc-title-link" href={pagePath(language, 'app')}>{strings.appPage.name}</a>
        </h2>
        <div className="section-body">
          <PhoneApp strings={strings} language={language} />
        </div>
      </section>

      <section className="section" aria-labelledby="landing-faq">
        <h2 id="landing-faq">{t.faqTitle}</h2>
        <div className="section-body faq">
          {t.faq.map((item) => (
            <details key={item.q}>
              <summary>{item.q}</summary>
              <p>
                <RichText parts={item.a} link={REPOSITORY} />
              </p>
            </details>
          ))}
        </div>
      </section>

      {/* The end of the page: what keeps the camera safe, then the way into the installer. */}
      <section className="section" aria-labelledby="landing-safe">
        <h2 id="landing-safe">{t.safe}</h2>
        <div className="section-body">
          <ul className="landing-facts">
            {t.facts.map(([title, text]) => (
              <li key={title}>
                <h3>{title}</h3>
                <p>{text}</p>
              </li>
            ))}
            <li>
              <h3>{t.fastFact[0]}</h3>
              <p>
                {t.fastFact[1]} <a href={fastbootPath(language)}>{t.fastFact[2]}</a>
              </p>
            </li>
          </ul>
          <Press strings={strings} language={language} />
          <a className="download landing-install landing-safe-install" href={installPath(language)}>
            {t.install}
          </a>
        </div>
      </section>
    </>
  );
}

/** The sites that wrote about GRKit, each a link to its article, then the resources page. */
function Press({ strings, language }: { strings: Strings; language: Language }) {
  const [before, after] = strings.landing.press;
  const items = pressFor(language);
  // The list is joined as the language joins one, such as "A, B, and C" or "A、B和C".
  const parts = new Intl.ListFormat(language, { type: 'conjunction' }).formatToParts(items.map((item) => item.source));
  let next = 0;
  return (
    <p className="note landing-press">
      {before}
      {parts.map((part, index) => {
        if (part.type === 'literal') return part.value;
        const item = items[next++]!;
        return (
          <a key={index} href={item.href} target="_blank" rel="noreferrer">
            {item.source}
          </a>
        );
      })}
      {after} <a href={resourcesPath(language)}>{strings.resourcesLink}</a>
    </p>
  );
}

/** The author and the license of a photo, as a link to its source page. */
function Credit({ photo, camera = false }: { photo: Photo; camera?: boolean }) {
  const { author, license, source } = LANDING_PHOTOS[photo];
  return (
    <a href={source} target="_blank" rel="noreferrer">
      {author} · {license}
      {camera && ` · ${LANDING_PHOTOS[photo].camera}`}
    </a>
  );
}

/**
 * The main action: the installer page, which writes the card or downloads GRKit.zip, the cameras
 * it supports, and what it does on this device.
 */
function InstallAction({ strings, language, canWrite }: { strings: Strings; language: Language; canWrite: boolean }) {
  const t = strings.landing;
  return (
    <div className="landing-action">
      <a className="download landing-install" href={installPath(language)}>
        {t.install}
      </a>
      <p className="note">{sentences(t.supports, canWrite ? t.installNote : t.installNoteZip)}</p>
    </div>
  );
}

/** The features whose screenshots stand for the app on the home page. */
const APP_SCREENS = ['looks', 'recipes'] as const;

/** The stores for this device: its own on a phone or a tablet, both on a computer. */
function deviceStores(): readonly Store[] {
  if (typeof navigator !== 'undefined') {
    const device = navigator as DeviceNavigator;
    if (isAppleMobileDevice(device)) return ['appStore'];
    if (isAndroidDevice(device)) return ['googlePlay'];
  }
  return ['appStore', 'googlePlay'];
}

/** The GRKit phone app: what it does and where to get it. A computer also gets the QR code of the app page. */
function PhoneApp({ strings, language }: { strings: Strings; language: Language }) {
  const page = strings.appPage;
  const stores = deviceStores();
  return (
    <div className="landing-app">
      <div className="landing-app-copy">
        <p className="landing-app-lead">{strings.grkitAppNote}</p>
        <div className="landing-app-stores">
          {stores.map((store) => (
            <StoreBadge key={store} store={store} strings={strings} language={language} />
          ))}
        </div>
        {stores.length > 1 && (
          <div className="landing-app-code">
            <img src={`/qr/app-${language.toLowerCase()}.svg`} alt="" width="112" height="112" loading="lazy" />
            <p className="note">{strings.appOfferScan}</p>
          </div>
        )}
        <p className="note">{page.needs}</p>
      </div>
      <div className="landing-app-screens">
        {APP_SCREENS.map((feature) => (
          <img
            key={feature}
            src={`/app-screens/${feature}.${appScreenLanguage(language)}.jpg`}
            alt={page.features[feature][0]}
            width="540"
            height="1173"
            loading="lazy"
          />
        ))}
      </div>
    </div>
  );
}

/**
 * The hero: the Standard development against the picked film look, which the handle compares,
 * and the looks to pick from. Only the look is labeled.
 */
function Looks({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  const [look, setLook] = useState<Look>(LANDING_LOOKS[0]);
  const comparison = useReactCompareSlider({ clip: 'itemTwo' });
  return (
    <div className="landing-looks" ref={prefetchLooks}>
      <div className="frame">
        <Provider {...comparison}>
          <Root className="image-comparison">
            <Item item="itemOne">
              <Picture
                picture={landingPicture('looks/standard.jpg', 1200)}
                sizes={LANDING_SIZES}
                alt={`${strings.samplePhoto} — ${strings.original}`}
                fetchPriority="high"
              />
            </Item>
            <Item item="itemTwo" className="comparison-effect">
              <Picture
                picture={lookPicture(look)}
                sizes={LANDING_SIZES}
                alt={`${strings.samplePhoto} — ${look.name}`}
                fetchPriority="high"
              />
            </Item>
            <HandleRoot aria-label={strings.compare}>
              <Handle buttonStyle={{ width: 32, height: 32, gap: '0.2rem' }} />
            </HandleRoot>
          </Root>
        </Provider>
        <span className="tag">{look.name}</span>
      </div>
      <div className="landing-looks-meta">
        <p className="landing-look-name">{look.name}</p>
        <p className="note">
          <Credit photo="kitchen" camera />
        </p>
      </div>
      <div className="landing-strip" role="group" aria-label={t.looks}>
        {LANDING_LOOKS.map((item) => (
          <button
            key={item.name}
            type="button"
            className="landing-film"
            aria-pressed={item === look}
            onClick={() => setLook(item)}
          >
            <EffectIcon effect={{ icon: '', cover: item.cover }} />
            <span>{item.name}</span>
          </button>
        ))}
        {/* The strip shows a few looks; the last tile says how many more the installer offers. */}
        <a
          className="landing-film landing-more"
          href={`${installPath(language)}#effects-label`}
          aria-label={t.moreLooksCount(BUILT_IN_LOOKS - LANDING_LOOKS.length)}
        >
          <span className="landing-more-tile" aria-hidden="true">
            +{BUILT_IN_LOOKS - LANDING_LOOKS.length}
          </span>
          <span aria-hidden="true">{t.moreLooks}</span>
        </a>
      </div>
    </div>
  );
}

const lookPicture = (look: Look) => landingPicture(`looks/${look.image}.jpg`, 1200);

/** The other looks load while the visitor reads, so a pick shows at once. */
const prefetchLooks = (element: HTMLElement | null) => {
  if (element) prefetchPictures(LANDING_LOOKS.slice(1).map(lookPicture), LANDING_SIZES);
};

/** Framing: the 3:2 display with the frame and guides, and the photo that the camera records. */
function Framing({ strings }: { strings: Strings }) {
  const t = strings.landing;
  const [ratio, setRatio] = useState<(typeof LANDING_RATIOS)[number]>(LANDING_RATIOS[0]);
  const [guide, setGuide] = useState<LandingGuide>('thirds');
  const image = landingPicture('looks/portra-400.jpg', 1200);
  return (
    <div className="landing-framing">
      <div className="landing-choices" role="group" aria-label={strings.moduleNames.framing}>
        {LANDING_RATIOS.map((item) => (
          <button
            key={item.label}
            type="button"
            className="button small landing-ratio"
            aria-pressed={item === ratio}
            onClick={() => setRatio(item)}
          >
            {item.label}
          </button>
        ))}
      </div>
      <div className="landing-framing-views">
        <figure>
          <div className="landing-display">
            <Picture picture={image} sizes={LANDING_SIZES} alt="" />
            <div className="landing-crop" style={{ width: `${cropWidth(ratio.ratio)}%`, aspectRatio: ratio.ratio }}>
              <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
                {guideLines(guide, ratio.ratio).map((points, index) => (
                  <polyline key={index} points={points.map(([x, y]) => `${x},${y}`).join(' ')} />
                ))}
              </svg>
            </div>
          </div>
          <figcaption>
            <b>{t.display}</b> 3:2
          </figcaption>
          {/* The guides show on the display, so their choices sit under it. */}
          <div className="landing-choices" role="group" aria-label={strings.moduleNames.guides}>
            <span className="landing-choices-label">{strings.moduleNames.guides}</span>
            {LANDING_GUIDES.map((item, index) => (
              <button
                key={item}
                type="button"
                className="button small"
                aria-pressed={item === guide}
                onClick={() => setGuide(item)}
              >
                {t.guideRows[index]}
              </button>
            ))}
          </div>
        </figure>
        <figure>
          <div className="landing-shot" style={{ width: `${shotWidth(ratio.ratio)}%`, aspectRatio: ratio.ratio }}>
            <Picture picture={image} sizes={LANDING_SIZES} alt={`${strings.samplePhoto} — ${ratio.label}`} />
          </div>
          <figcaption>
            <b>{t.photo}</b> {ratio.label}
          </figcaption>
        </figure>
      </div>
    </div>
  );
}

/** Crop: the photo at 28 mm, or its center at a longer focal length, as the camera records it. */
function CropDetail({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  const [index, setIndex] = useState(3);
  const focal = LANDING_CROPS[index]!;
  return (
    <figure className="landing-detail">
      <div className="landing-crop-view">
        <Picture
          picture={landingPicture('looks/portra-400.jpg', 1200)}
          sizes={LANDING_SIZES}
          alt={`${strings.moduleNames.crop} — ${focal} mm`}
          style={{ transform: `scale(${focal / LANDING_CROPS[0]})` }}
          width="1200"
          height="800"
          loading="lazy"
        />
        <span className="tag">{focal} mm</span>
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="composition" hash="crop">{strings.moduleNames.crop}</DocLink>
        </h3>
        <p>{t.cropText}</p>
        <Choices
          labels={LANDING_CROPS.map((value) => `${value} mm`)}
          value={index}
          onChange={setIndex}
          label={strings.moduleNames.crop}
        />
        <p className="note"><Credit photo="kitchen" /></p>
      </figcaption>
    </figure>
  );
}

/** Border: the whole 3:2 photo inside the white border of the style. */
function BorderDetail({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  const [style, setStyle] = useState(2);
  const { side, bottom } = LANDING_BORDERS[style]!;
  // The photo takes PRINT_PHOTO of the card width (cqw), so its short side is two thirds of that,
  // and each band is its share of the short side.
  return (
    <figure className="landing-detail">
      <div className="landing-border-view">
        <div
          className="landing-print"
          style={{ padding: `${side * SHORT}cqw ${side * SHORT}cqw ${bottom * SHORT}cqw` }}
        >
          <Picture
            picture={landingPicture('looks/portra-400.jpg', 1200)}
            sizes={LANDING_SIZES}
            alt={`${strings.moduleNames.border} — ${t.borderStyles[style]}`}
            style={{ width: `${PRINT_PHOTO}cqw` }}
            width="1200"
            height="800"
            loading="lazy"
          />
        </div>
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="border">{strings.moduleNames.border}</DocLink>
        </h3>
        <p>{t.borderText}</p>
        <Choices labels={t.borderStyles} value={style} onChange={setStyle} label={strings.moduleNames.border} />
        <p className="note"><Credit photo="kitchen" /></p>
      </figcaption>
    </figure>
  );
}

/** The width of the photo in the Border card, in percent of the card width, and its short side. */
const PRINT_PHOTO = 66;
const SHORT = (PRINT_PHOTO * 2) / 3;

/**
 * Recipes: each preset of the site, the photo that the camera developed with the recipe against
 * the same photo without it, and the author of a community recipe.
 */
function Recipes({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  const r = RECIPE_STRINGS[language];
  const presets = PRESETS.filter((preset) => PRESET_PICTURES[preset.id]);
  const [id, setId] = useState(presets[0]?.id ?? '');
  const comparison = useReactCompareSlider({ clip: 'itemTwo' });
  const preset = presets.find((item) => item.id === id);
  const picture = PRESET_PICTURES[id];
  if (!preset || !picture) return null;
  const name = preset.recipes[0]?.name ?? preset.id;
  const photo = LANDING_PHOTOS[picture.photo];
  return (
    <div className="landing-recipes">
      <div className="frame landing-recipe-frame">
        <Provider {...comparison}>
          <Root className="image-comparison">
            <Item item="itemOne">
              <Picture picture={picture.original} sizes={LANDING_SIZES} alt={`${name} — ${strings.original}`} />
            </Item>
            <Item item="itemTwo" className="comparison-effect">
              <Picture picture={picture.recipe} sizes={LANDING_SIZES} alt={name} />
            </Item>
            <HandleRoot aria-label={strings.compare}>
              <Handle buttonStyle={{ width: 32, height: 32, gap: '0.2rem' }} />
            </HandleRoot>
          </Root>
        </Provider>
        <span className="tag">{name}</span>
      </div>
      <div className="landing-recipe-meta">
        <Choices labels={presets.map((item) => item.recipes[0]?.name ?? item.id)} value={presets.indexOf(preset)} onChange={(index) => setId(presets[index]!.id)} label={strings.moduleNames.recipes} />
        <p>{r.presetText[preset.id]}</p>
        <p className="note">
          {preset.author && preset.source && (
            <>
              {r.by(preset.author)} ·{' '}
              <a href={preset.source} target="_blank" rel="noreferrer">
                {r.original}
              </a>{' '}
              ·{' '}
            </>
          )}
          <a href={photo.source} target="_blank" rel="noreferrer">
            {photo.author} · {photo.license}
          </a>
        </p>
        <div className="landing-choices">
          <a className="button small landing-link-button" href={`${installPath(language)}#recipes-label`}>
            {t.recipesLink}
          </a>
        </div>
      </div>
    </div>
  );
}

const DATE_LOOKS = ['classic', 'gr1s', 'gr2'] as const;

function DateDetail({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  const [look, setLook] = useState(0);
  return (
    <figure className="landing-detail">
      <div className="landing-zoom">
        <Picture
          picture={landingPicture(`date-${DATE_LOOKS[look]}.jpg`, 800)}
          sizes={LANDING_SIZES}
          alt={`${strings.moduleNames.dateStamp} — ${t.dateLooks[look]}`}
          width="800"
          height="600"
          loading="lazy"
        />
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="date-imprint">{strings.moduleNames.dateStamp}</DocLink>
        </h3>
        <p>{t.dateText}</p>
        <Choices labels={t.dateLooks} value={look} onChange={setLook} label={strings.moduleNames.dateStamp} />
        <p className="note"><Credit photo="tram" /></p>
      </figcaption>
    </figure>
  );
}

function GlowDetail({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  // 0 Off, 1 Bloom, 2 Halation, each at the Medium strength.
  const [kind, setKind] = useState(1);
  const image = ['glow-off.jpg', 'bloom.jpg', 'halation.jpg'][kind]!;
  return (
    <figure className="landing-detail">
      <div className="landing-zoom">
        <Picture
          picture={landingPicture(image, 720)}
          sizes={LANDING_SIZES}
          alt={`${strings.moduleNames.glow} — ${t.glowKinds[kind]}`}
          width="720"
          height="540"
          loading="lazy"
        />
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="glow">{strings.moduleNames.glow}</DocLink>
        </h3>
        <p>{t.glowText}</p>
        <Choices labels={t.glowKinds} value={kind} onChange={setKind} label={strings.moduleNames.glow} />
        <p className="note"><Credit photo="street" /></p>
      </figcaption>
    </figure>
  );
}

function GrainDetail({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  // 1 Weak to 4 Extra Strong.
  const [level, setLevel] = useState(2);
  return (
    <figure className="landing-detail">
      <div className="landing-zoom">
        <Picture
          picture={landingPicture(`grain-${level}.jpg`, 720, false)}
          sizes={LANDING_SIZES}
          alt={`${strings.moduleNames.grain} — ${t.grainLevels[level - 1]}`}
          width="720"
          height="540"
          loading="lazy"
        />
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="grain">{strings.moduleNames.grain}</DocLink>
        </h3>
        <p>{t.grainText}</p>
        <Choices
          labels={t.grainLevels}
          value={level - 1}
          onChange={(value) => setLevel(value + 1)}
          label={strings.moduleNames.grain}
        />
        <p className="note"><Credit photo="tram" /></p>
      </figcaption>
    </figure>
  );
}

/** The kept colors of the Partial Color card, after Off, as the names of its pictures. */
const PARTIAL_COLORS = ['off', 'red', 'yellow'] as const;

/** Partial Color: the Havana photo that the camera recorded with Tri-X 400 and each kept color. */
function PartialColorDetail({ strings, language }: { strings: Strings; language: Language }) {
  const t = strings.landing;
  const [title, text] = t.partial;
  // Yellow keeps the car in front.
  const [color, setColor] = useState(2);
  return (
    <figure className="landing-detail">
      <div className="landing-zoom">
        <Picture
          picture={landingPicture(`partial-${PARTIAL_COLORS[color]}.jpg`, 1200)}
          sizes={LANDING_SIZES}
          alt={`${title} — ${t.partialColors[color]}`}
          width="720"
          height="480"
          loading="lazy"
        />
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="partial-color">{title}</DocLink>
        </h3>
        <p>{text}</p>
        <Choices labels={t.partialColors} value={color} onChange={setColor} label={title} />
        <p className="note"><Credit photo="havana" /></p>
      </figcaption>
    </figure>
  );
}

function Choices({
  labels,
  value,
  onChange,
  label,
}: {
  labels: readonly string[];
  value: number;
  onChange: (value: number) => void;
  label: string;
}) {
  return (
    <div className="landing-choices" role="group" aria-label={label}>
      {labels.map((text, index) => (
        <button
          key={text}
          type="button"
          className="button small"
          aria-pressed={index === value}
          onClick={() => onChange(index)}
        >
          {text}
        </button>
      ))}
    </div>
  );
}

/**
 * LUT import: the sample photo in Standard on the left and with a film look on the right, as an
 * imported LUT changes it, and a link to the import on the install page. A row under the cards:
 * the picture in the place of a card, the text beside it.
 */
function LutDetail({ strings, language }: { strings: Strings; language: Language }) {
  const [title, text, link] = strings.landing.lut;
  return (
    <figure className="landing-detail landing-lut-row">
      <div className="landing-zoom landing-lut">
        <Picture
          picture={landingPicture('looks/standard.jpg', 1200)}
          sizes={LANDING_SIZES}
          alt=""
          width="720"
          height="480"
          loading="lazy"
        />
        <Picture
          className="landing-lut-after"
          picture={landingPicture('looks/velvia-100.jpg', 1200)}
          sizes={LANDING_SIZES}
          alt={`${strings.samplePhoto} — ${title}`}
          width="720"
          height="480"
          loading="lazy"
        />
        <span className="tag">LUT</span>
      </div>
      <figcaption>
        <h3>
          <DocLink language={language} doc="film-look">{title}</DocLink>
        </h3>
        <p>{text}</p>
        {/* A link in the place where the other cards have their choices, styled as one of them. */}
        <div className="landing-choices">
          <a className="button small landing-link-button" href={`${installPath(language)}#effects-label`}>
            {link}
          </a>
        </div>
        <p className="note">
          <Credit photo="kitchen" />
        </p>
      </figcaption>
    </figure>
  );
}

/**
 * The title of a feature as a link to its doc. Search engines find the docs through these links,
 * and a reader can open the details of the feature.
 */
function DocLink({ language, doc, hash, children }: { language: Language; doc: DocSlug; hash?: string; children: string }) {
  return (
    <a className="doc-title-link" href={`${pagePath(language, `docs/${doc}`)}${hash ? `#${hash}` : ''}`}>
      {children}
    </a>
  );
}
