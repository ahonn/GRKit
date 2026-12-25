// Generated from effects/. Do not edit: change the effects there, then run
// GRKIT_UPDATE_GENERATED=1 pnpm vitest run src/looks.test.ts

/** The page names of the film looks. */
export const LOOK_SLUGS = [
  "aerocolor-iv",
  "astia-100f",
  "delta-100",
  "double-x-5222",
  "ektachrome-e100",
  "ektar-100",
  "eterna-500t",
  "fuji-160c",
  "fujicolor-c200",
  "gold-200",
  "hp5-plus-400",
  "instax",
  "kodachrome-64",
  "neopan-acros",
  "portra-160",
  "portra-160-vc",
  "portra-400",
  "portra-800",
  "portra-800-push-1",
  "portra-800-push-2",
  "precisa-100",
  "pro-400h",
  "provia-100f",
  "superia-400",
  "t-max-400",
  "tri-x-400",
  "tri-x-400-red",
  "ultramax-400",
  "velvia-100",
  "verita-200d",
  "vision3-200t",
  "vision3-250d",
  "vision3-500t",
  "vision3-50d",
  "vista-200",
  "xp2-super"
] as const;

export type LookSlug = (typeof LOOK_SLUGS)[number];
