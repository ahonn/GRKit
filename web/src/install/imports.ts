import { readFile, type CardDirectory } from '../card';
import { schemeOnCard, type CardSession } from '../cardSession';
import { cardCustomizations, mergeCustomizations, restoredCustomizations, type LibraryItem } from '../customCovers';
import type { Catalog, ImportedEffect } from '../catalog';
import { IMPORTS_FILE, nativeTone, readLibrary, withDetails } from '../import/library';
import { restoreImports } from '../import/lut';
import { NATIVE_LOOKS } from '../import/native';
import { isLutImportId } from '../import/names';
import { saveImport } from '../import/store';
import { coverPixels, effectLabel } from '../package';
import { individualCover, nativeLook, type CoverScheme, type Customizations } from '../packageCovers';

export interface ImportLibrary {
  allImported: readonly ImportedEffect[];
  customizations: Customizations;
  scheme: CoverScheme;
  keepCustomizations: (value: Customizations) => void;
  keepScheme: (value: CoverScheme) => void;
  setImported: (value: readonly ImportedEffect[]) => void;
}

/**
 * Adds what a card or a package keeps and this browser lacks: the LUT imports and native looks
 * of its import library, or without one, its effect files of LUT imports, the custom covers of
 * site film looks whose file still has them, and the custom names of site film looks. `source`
 * names the card or the ZIP. The effect files tell the cover scheme (`schemeOnCard`). A card adds
 * the customizations that this browser lacks; a ZIP restore (`restore`) replaces those of the
 * site film looks that it holds. Returns the added imports, and the imports, the customizations
 * and the scheme of the page after the change.
 */
export async function adoptImports(
  { allImported, customizations, scheme, keepCustomizations, keepScheme, setImported }: ImportLibrary,
  root: CardDirectory,
  session: CardSession,
  source: string,
  catalog: Catalog,
  restore = false,
): Promise<{
  added: ImportedEffect[];
  imports: readonly ImportedEffect[];
  custom: Customizations;
  cover: CoverScheme;
}> {
  const library = await readFile(root, IMPORTS_FILE);
  const entries = library ? await readLibrary(library).catch(() => []) : [];
  // The details join the restored imports by the ID of each library effect.
  const items: (LibraryItem & { effect: Uint8Array })[] = [];
  for (const entry of entries) {
    const label = await effectLabel(entry.effect);
    if (label) items.push({ id: label.id, details: entry.details, effect: entry.effect });
  }
  const cardCustoms = await cardCustomizations(
    items,
    catalog.effects,
    async (id) => {
      const bytes = session.contents?.get(id);
      return (bytes && (await effectLabel(bytes))) || undefined;
    },
    coverPixels,
  );
  const held = new Set(catalog.effects.filter((effect) => session.effects.has(effect.id)).map((effect) => effect.id));
  const custom = restore
    ? restoredCustomizations(customizations, cardCustoms, held)
    : mergeCustomizations(customizations, cardCustoms);
  if (restore || cardCustoms.size > 0) keepCustomizations(custom);
  // The built-in looks with an individual cover on the card: site film looks with a custom cover,
  // and native looks whose entry records another cover than their gray and film box covers.
  const individual = new Set([
    ...[...cardCustoms].filter(([, own]) => own.cover).map(([id]) => id),
    ...items
      .filter((item) => item.details.kind === 'native' && individualCover(nativeLook(item.id)?.cover, item.details.cover))
      .map((item) => item.id),
  ]);
  const cover = await schemeOnCard(session, [...catalog.effects, ...NATIVE_LOOKS], individual, scheme);
  keepScheme(cover);
  if (!catalog.baseGamma) return { added: [], imports: allImported, custom, cover };
  const details = new Map(items.map((item) => [item.id, item.details] as const));
  const files = [
    ...items
      .filter((item) => item.details.kind !== 'cover')
      .map((item) => ({ bytes: item.effect, tone: nativeTone(item.details) })),
    ...session.extra
      .filter((effect) => isLutImportId(effect.id))
      .map((effect) => ({ bytes: effect.card.bytes })),
  ];
  const { effects } = await restoreImports(
    files,
    source,
    catalog.baseGamma,
    [...catalog.effects, ...allImported].map((effect) => effect.id),
    new AbortController().signal,
  );
  const added = effects.map((effect) => withDetails(effect, details.get(effect.id)));
  if (added.length === 0) return { added, imports: allImported, custom, cover };
  const ids = new Set(added.map((effect) => effect.id));
  const imports = [...allImported.filter((item) => !ids.has(item.id)), ...added];
  setImported(imports);
  for (const effect of added) void saveImport(effect);
  return { added, imports, custom, cover };
}
