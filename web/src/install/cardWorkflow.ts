import { prepareInstall } from '../installPlan';
import { rescanInstall } from '../installExecutor';
import { changedOnCard, packageEffects as cardPackageEffects, type CardSession } from '../cardSession';
import { PREVIEW_TARGET } from '../cameras';
import { loadCatalog } from '../catalog';
import { encodeLibrary } from '../import/library';
import { guideLanguage } from '../i18n';
import { buildCardFiles, libraryImports } from '../package';
import type { PictureChoice } from '../shutdownPicture';
import type { RecipeLibrary } from '../recipeLibrary';
import { checkedEffects, leftOutEffects, type PackageInput } from './packageBuild';

/** A retry must rescan the card before computing differences or generating the next plan. */
export async function prepareCardWrite(
  input: PackageInput,
  session: CardSession,
  paths: ReadonlySet<string>,
  recipeLibrary: Pick<RecipeLibrary, 'cardChange' | 'packageRecipes'>,
  picture: PictureChoice,
  events: {
    differences: (changed: ReadonlySet<string>) => void;
    progress: (received: number) => void;
    rescan: () => void;
  },
) {
  const { camera, targets, plan, imported, language, allImported, scheme, customizations } = input;
  const checked = await checkedEffects(input);
  const effects = plan.includeEffects ? cardPackageEffects(checked) : [];
  const catalog = await loadCatalog(PREVIEW_TARGET);
  if (paths.size) {
    events.rescan();
    session = await rescanInstall(session, [...catalog.effects, ...imported], paths);
  }
  // Fresh differences, so a write right after a change of the covers still rewrites the files.
  const changedFiles = plan.includeEffects
    ? await changedOnCard(session, catalog.effects, imported, customizations, scheme)
    : new Set<string>();
  events.differences(changedFiles);
  const files = await buildCardFiles(
    targets,
    camera.id,
    effects,
    plan.modules,
    guideLanguage(language),
    async (covers) => encodeLibrary(await libraryImports(allImported, scheme), covers),
    events.progress,
    null,
    await leftOutEffects(input, effects),
    customizations,
    scheme,
  );
  const install = await prepareInstall(session, files, {
    version: __GRKIT_VERSION__, modules: plan.modules, includeEffects: plan.includeEffects,
    checked, changed: changedFiles, catalog: catalog.effects, imported, scheme,
    recipeChange: recipeLibrary.cardChange(session), recipes: recipeLibrary.packageRecipes, picture,
  });
  return { install, effectCount: plan.includeEffects ? checked.length : 0 };
}
