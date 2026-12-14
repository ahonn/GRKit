import { planChanges, RECIPE_FILE, RECIPES_PACKAGE, SHUTDOWN_PICTURE, type CardChanges, type CardFile } from './card';
import { coverLibraryAdds, libraryChanges, type CardSession } from './cardSession';
import type { CatalogEffect, ImportedEffect, PackageEffect } from './catalog';
import type { CoverScheme } from './packageCovers';
import { writeRecipeFile, type Recipe } from './recipes';
import { pictureChange, type PictureChoice } from './shutdownPicture';

interface Selection {
  version: string;
  modules: readonly string[];
  includeEffects: boolean;
  checked: readonly PackageEffect[];
  changed: ReadonlySet<string>;
  catalog: readonly CatalogEffect[];
  imported: readonly ImportedEffect[];
  scheme: CoverScheme;
  recipeChange: CardChanges['recipes'];
  recipes: readonly Recipe[] | null;
  picture: PictureChoice;
}

/** Prepare all writes and removals without mutating the generated package or the card. */
export async function prepareInstall(session: CardSession, generated: readonly CardFile[], selection: Selection) {
  const { version, modules, includeEffects, checked, changed, catalog, imported, scheme, recipeChange, recipes, picture } = selection;
  const files = [...generated];
  const changes = planChanges(session.state, version, modules, includeEffects ? {
    before: [...session.effects.keys()], after: checked.map(effect => effect.id), changed: [...changed],
  } : null, recipeChange, pictureChange(session.state.shutdownPicture, picture));
  if (session.written && changes.grkit === 'update') changes.grkit = 'same';
  const library = await libraryChanges(session, files, checked,
    [...changes.addEffects, ...changes.updateEffects], changes.removeEffects);
  library.add.push(...await coverLibraryAdds(session, changed, catalog, imported, library.add, scheme));
  if (changes.recipes === 'write' && recipes) {
    const text = await writeRecipeFile(recipes, session.family, session.state.recipeText ?? '');
    files.push({ path: RECIPE_FILE, bytes: new TextEncoder().encode(text) });
    library.remove.push(RECIPES_PACKAGE);
  }
  if (changes.shutdown === 'write' && picture instanceof Uint8Array) {
    files.push({ path: SHUTDOWN_PICTURE, bytes: picture });
  } else if (changes.shutdown === 'remove') {
    library.remove.push(SHUTDOWN_PICTURE);
  }
  return { session, files, library, changes, known: [...catalog, ...imported] };
}

export type InstallPlan = Awaited<ReturnType<typeof prepareInstall>>;
