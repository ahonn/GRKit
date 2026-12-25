import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { avifWidths } from './avifWidths';
import { EFFECT_GROUPS } from './effectGroups';
import { LOOK_SIMILAR } from './generated/lookSimilar';
import { LOOK_SLUGS } from './generated/lookSlugs';
import { LANGUAGES } from './i18n';
import { pagePath, pathPage } from './languagePage';
import { LOOK_SITE_PAGES, RECIPE_PAGES } from './lookPages';
import { LOOK_WIDTH, presetOfPage, type Look } from './looks';
import { lookPageText } from './lookStrings';
import { PRESET_PICTURES } from './pictures';

const EFFECTS = new URL('../../effects/', import.meta.url);
const GENERATED = new URL('./generated/', import.meta.url);
const COMMAND = 'GRKIT_UPDATE_GENERATED=1 pnpm vitest run src/looks.test.ts';

interface EffectJson {
  effect_id: string;
  name: string;
  flags: number;
  icon: Look['cover'];
  film?: { type: 'negative' | 'positive'; use: 'still' | 'cine'; antihalation: 'strong' | 'weak'; iso: number };
  attribution: { target: string };
}

const MAKERS: Readonly<Record<string, string>> = { AGFA: 'Agfa', FUJIFILM: 'Fujifilm', ILFORD: 'Ilford', Kodak: 'Kodak' };

/** The film in an `attribution.target`, and what the look takes it from. It fails on an unknown form. */
function parseTarget(target: string): Pick<Look, 'film' | 'ei' | 'source'> {
  const rendering = /^(.+), as the (G'MIC Film LUTs Collection|t3mujinpack darktable style) renders it$/.exec(target);
  if (rendering) return { film: rendering[1]!, ei: null, source: rendering[2]!.startsWith('G') ? 'gmic' : 't3mujinpack' };
  const film = /^(.+?)(?: aerial negative| slide film,| color instant film|, developed| pushed| behind| on ).*$/.exec(target);
  if (!film) throw new Error(`No film in the attribution target "${target}"`);
  const pushed = /\(EI (\d+)\)/.exec(target);
  return { film: film[1]!, ei: pushed ? Number(pushed[1]) : null, source: null };
}

function look(effect: EffectJson): Look {
  const group = EFFECT_GROUPS[effect.effect_id];
  if (!group) throw new Error(`${effect.effect_id} has no group in effectGroups.ts`);
  const maker = MAKERS[effect.icon.brand];
  if (!maker) throw new Error(`No maker name for ${effect.icon.brand}`);
  // A number of four digits, such as 5222, is a product number and not a speed.
  const speed = /^[CE]?(\d{2,3})[A-Z]?$/.exec(effect.icon.number ?? '');
  const slug = effect.name.toLowerCase().replace(/ \+/g, '-push-').replace(/[^a-z0-9]+/g, '-');
  return {
    id: effect.effect_id,
    slug: slug as Look['slug'],
    name: effect.name,
    monochrome: (effect.flags & 1) !== 0,
    group,
    cover: effect.icon,
    maker,
    iso: speed ? Number(speed[1]) : null,
    ...parseTarget(effect.attribution.target),
    follow: effect.film ? { slide: effect.film.type === 'positive', scarlet: effect.film.antihalation === 'weak' } : null,
  };
}

const effects = readdirSync(EFFECTS)
  .sort()
  .filter((name) => existsSync(new URL(`${name}/effect.json`, EFFECTS)))
  .map((name) => JSON.parse(readFileSync(new URL(`${name}/effect.json`, EFFECTS), 'utf8')) as EffectJson);
const looks = effects.map(look).sort((a, b) => (a.name < b.name ? -1 : 1));

const header = `// Generated from effects/. Do not edit: change the effects there, then run\n// ${COMMAND}\n\n`;
const files = {
  'looks.ts': `${header}import type { Look } from '../looks';

/** The film looks of effects/, by name. */
export const LOOKS: readonly Look[] = ${JSON.stringify(looks, null, 2)};
`,
  'lookSlugs.ts': `${header}/** The page names of the film looks. */
export const LOOK_SLUGS = ${JSON.stringify(looks.map((item) => item.slug), null, 2)} as const;

export type LookSlug = (typeof LOOK_SLUGS)[number];
`,
};

describe('generated looks', () => {
  it.each(Object.entries(files))('%s matches effects/', (name, text) => {
    const file = new URL(name, GENERATED);
    if (process.env.GRKIT_UPDATE_GENERATED) writeFileSync(file, text);
    expect(readFileSync(file, 'utf8'), `Run ${COMMAND}`).toBe(text);
  });

  it('gives the speed that the film data has, except for a pushed film', () => {
    for (const effect of effects) {
      if (!effect.film) continue;
      const { iso, ei } = look(effect);
      expect(ei ?? iso, effect.name).toBe(effect.film.iso);
    }
  });
});

describe('look and recipe pages', () => {
  it('has the images and the similar looks of each look', () => {
    expect(Object.keys(LOOK_SIMILAR).sort()).toEqual([...LOOK_SLUGS].sort());
    for (const slug of ['standard', ...LOOK_SLUGS]) {
      for (const suffix of ['.jpg', ...avifWidths(LOOK_WIDTH).map((width) => `-${width}w.avif`)]) {
        expect(existsSync(new URL(`../public/looks/${slug}${suffix}`, import.meta.url)), slug + suffix).toBe(true);
      }
    }
  });

  it('credits each preset of another author and has its pictures', () => {
    for (const id of RECIPE_PAGES) {
      const preset = presetOfPage(id);
      expect(preset.author === null, id).toBe(preset.source === null);
      expect(PRESET_PICTURES[id], id).toBeDefined();
    }
  });

  it('opens each page at its address, with a title of its own in each language', () => {
    for (const { code } of LANGUAGES) {
      const titles = LOOK_SITE_PAGES.map((page) => {
        expect(pathPage(pagePath(code, page))).toEqual({ language: code, page });
        return lookPageText(code, page).title;
      });
      expect(new Set(titles).size, code).toBe(titles.length);
    }
    // The pages of share links keep their own addresses.
    expect(pathPage('/recipe/').page).toBe('recipe');
    expect(pathPage('/looks/no-such-look/').page).toBe('home');
  });
});

