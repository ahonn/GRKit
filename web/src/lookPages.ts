// The addresses of the film look and recipe pages. The edge worker loads this module through
// languagePage.ts, so it holds only the names; the data is in looks.ts.
import { LOOK_SLUGS, type LookSlug } from './generated/lookSlugs';

/**
 * The presets (`generated/recipes.ts`) that have a page. A preset of another author gets one only
 * after somebody read its source page and found nothing there against publishing the settings.
 */
export const RECIPE_PAGES = [
  'cinestill-800t',
  'cotton-color-400',
  'candy-color-400',
  'lanzarote',
  'dante-sisofo-street-bw',
] as const;

export type RecipePageId = (typeof RECIPE_PAGES)[number];

export type LookSitePage = 'looks' | `looks/${LookSlug}` | 'recipes' | `recipes/${RecipePageId}`;

export const LOOK_SITE_PAGES: readonly LookSitePage[] = [
  'looks',
  ...LOOK_SLUGS.map((slug) => `looks/${slug}` as const),
  'recipes',
  ...RECIPE_PAGES.map((id) => `recipes/${id}` as const),
];

/** Whether `page` is one of LOOK_SITE_PAGES. `recipe` and `filmlook` are the pages of share links. */
export function isLookPage(page: string): page is LookSitePage {
  return page === 'looks' || page === 'recipes' || page.startsWith('looks/') || page.startsWith('recipes/');
}
