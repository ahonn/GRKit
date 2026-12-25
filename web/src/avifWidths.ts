// The page and the scripts that build the pictures share this. It has no imports, so Node can load it.

/** The smaller widths of the AVIF copies of a picture, for the screens that show it smaller. */
const AVIF_STEPS = [400, 800] as const;

/**
 * The widths of the AVIF copies that scripts/avif.mjs writes next to each JPEG in
 * public/landing/, public/recipes/, and public/looks/, as `<name>-<width>w.avif`: the width of the JPEG, and
 * the smaller steps unless `resize` is false. The Grain pictures keep only their full size,
 * because a smaller size averages the grain away.
 */
export function avifWidths(width: number, resize = true): number[] {
  return [...(resize ? AVIF_STEPS.filter((step) => step < width) : []), width];
}
