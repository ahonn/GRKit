import type { Camera } from '../cameras';
import { loadCatalog, type CardEffect, type ImportedEffect, type PackageEffect } from '../catalog';
import { encodeLibrary } from '../import/library';
import { guideLanguage, type Language } from '../i18n';
import { buildPackage, libraryImports } from '../package';
import type { CoverScheme, Customizations } from '../packageCovers';
import { resolveSelection, type Selection } from '../selection';
import type { ModulePlan } from '../modules';
import type { RecipeLibrary } from '../recipeLibrary';

/** Inputs captured together when the user starts a card write or a ZIP download. */
export interface PackageInput {
  camera: Camera;
  targets: readonly string[];
  plan: ModulePlan;
  language: Language;
  selection: Selection;
  imported: readonly ImportedEffect[];
  cardExtra: readonly CardEffect[];
  allImported: readonly ImportedEffect[];
  customizations: Customizations;
  scheme: CoverScheme;
}

/**
 * The checked effects of the table. The builds of a camera have the same effects, so the first
 * build's catalog serves the package. Imported effects do not depend on the target.
 */
export async function checkedEffects({ targets, selection, imported, cardExtra }: PackageInput): Promise<PackageEffect[]> {
  const catalog = (await loadCatalog(targets[0]!)).effects;
  const others = [...imported, ...cardExtra];
  const checked = resolveSelection(
    selection,
    catalog.map((effect) => effect.id),
    others.map((effect) => effect.id),
  );
  return [...catalog, ...others].filter((effect) => checked.has(effect.id));
}

/**
 * The `.GRF` files of the site effects that `effects` leaves out, while Film Look is on: the
 * camera then does not list them, also when an earlier package put them on the card.
 */
export async function leftOutEffects({ plan, targets }: PackageInput, effects: readonly PackageEffect[]): Promise<string[]> {
  if (!plan.includeEffects) return [];
  const chosen = new Set(effects.map((effect) => effect.id));
  return (await loadCatalog(targets[0]!)).effects
    .filter((effect) => !chosen.has(effect.id))
    .map((effect) => effect.file);
}

export async function buildZip(
  input: PackageInput,
  recipeLibrary: Pick<RecipeLibrary, 'packageBytes'>,
  progress: (received: number, retrying: boolean) => void,
) {
  const { plan, targets, camera, language, allImported, scheme, customizations } = input;
  const effects = plan.includeEffects ? await checkedEffects(input) : [];
  const recipes = await recipeLibrary.packageBytes();
  const blob = await buildPackage(
    targets,
    camera.id,
    effects,
    plan.modules,
    guideLanguage(language),
    async (covers) => encodeLibrary(await libraryImports(allImported, scheme), covers),
    progress,
    recipes,
    await leftOutEffects(input, effects),
    customizations,
    scheme,
  );
  return { blob, count: effects.length };
}
