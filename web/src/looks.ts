// The film looks and the recipes that have a page of their own (`/looks/` and `/recipes/`).
import type { Cover } from './catalog';
import { packagingColors } from './coverPalette';
import type { EffectGroup } from './effectGroups';
import { PRESETS } from './generated/recipes';
import { LOOKS } from './generated/looks';
import type { LookSlug } from './generated/lookSlugs';
import { RECIPE_PAGES, type LookSitePage, type RecipePageId } from './lookPages';
import type { Preset } from './recipes';

/** The collections of film renderings that looks come from. */
export const LOOK_SOURCES = { gmic: "G'MIC Film LUTs Collection", t3mujinpack: 't3mujinpack' } as const;
export type LookSource = keyof typeof LOOK_SOURCES;

/** One look of effects/, as `looks.test.ts` generates it into `generated/looks.ts`. */
export interface Look {
  id: string;
  slug: LookSlug;
  name: string;
  monochrome: boolean;
  group: EffectGroup;
  cover: Omit<Cover, 'colors'>;
  /** The film with its maker, as the effect names it. */
  film: string;
  maker: string;
  /** The speed in the name of the film. Null when the name has none. */
  iso: number | null;
  /** The exposure index of a pushed film. */
  ei: number | null;
  /** The collection whose rendering of the film the look follows. Null for a model of the film itself. */
  source: LookSource | null;
  /** What Follow Film sets. Null for a look without film data, which it leaves alone. */
  follow: { slide: boolean; scarlet: boolean } | null;
}

/** The width of the images in public/looks/ (scripts/build-looks.mjs). */
export const LOOK_WIDTH = 800;

/**
 * The looks that search engines do not index: the pages of the pushed Portra 800 looks say almost
 * the same as that of Portra 800.
 */
const UNINDEXED: ReadonlySet<LookSlug> = new Set<LookSlug>(['portra-800-push-1', 'portra-800-push-2']);

export function lookOf(slug: LookSlug): Look {
  const look = LOOKS.find((item) => item.slug === slug);
  if (!look) throw new Error(`No look has the page ${slug}`);
  return look;
}

export function presetOfPage(id: RecipePageId): Preset {
  const preset = PRESETS.find((item) => item.id === id);
  if (!preset) throw new Error(`No preset has the page ${id}`);
  return preset;
}

/** The recipes with a page that use `look`. */
export const recipesOf = (look: Look): Preset[] =>
  RECIPE_PAGES.map(presetOfPage).filter((preset) => preset.effect === look.id);

export const coverOf = ({ cover }: Look): Cover => ({
  ...cover,
  colors: packagingColors(cover.brand, cover.name, cover.template, cover.number ?? ''),
});

/** What a film look or recipe page shows. */
export type LookPageContent =
  | { kind: 'looks' }
  | { kind: 'look'; look: Look }
  | { kind: 'recipes' }
  | { kind: 'recipe'; preset: Preset };

export function lookPageContent(page: LookSitePage): LookPageContent {
  if (page === 'looks' || page === 'recipes') return { kind: page };
  if (page.startsWith('looks/')) return { kind: 'look', look: lookOf(page.slice('looks/'.length) as LookSlug) };
  return { kind: 'recipe', preset: presetOfPage(page.slice('recipes/'.length) as RecipePageId) };
}

/** Whether search engines index `page`. */
export function isIndexed(page: LookSitePage): boolean {
  const content = lookPageContent(page);
  return content.kind !== 'look' || !UNINDEXED.has(content.look.slug);
}
