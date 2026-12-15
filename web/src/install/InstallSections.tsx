import { use, type ReactNode } from 'react';
import type { CardChanges } from '../card';
import type { CardSession } from '../cardSession';
import { withCustomNames } from '../customCovers';
import { PREVIEW_TARGET } from '../cameras';
import { catalogResource, MAX_EFFECTS, type CardEffect, type ImportedEffect } from '../catalog';
import { CardChangesView, type CardMessage, type CardTask } from '../components/CardPanel';
import { RecipesSection } from '../components/RecipesSection';
import { RELEASE_URL } from '../components/SiteChrome';
import { sentences, type Strings } from '../i18n';
import { MODULES } from '../modules';
import type { Customizations } from '../packageCovers';
import { effectCode, withPreset, type Recipe } from '../recipes';
import { resolveSelection, type Selection } from '../selection';

interface ChangesSectionProps {
  strings: Strings;
  session: CardSession;
  selection: Selection;
  imported: readonly ImportedEffect[];
  cardEffects: readonly CardEffect[];
  /** The custom names of site film looks, which the changes show. */
  customizations: Customizations;
  changes: (session: CardSession, checked: readonly string[]) => CardChanges;
  modules: readonly string[];
  recipes: { label: string; text: string } | null;
  /** The label of the change of the shutdown picture. */
  shutdown: string;
  canWrite: boolean;
  busy: boolean;
  task: CardTask;
  message: CardMessage;
  onApply: () => void;
  links: ReactNode;
  hint?: ReactNode;
  termsUrl: string;
  camera: string;
  firmware: string;
}

/** The checked effect IDs of `selection`. Before the first change, it needs the catalog. */
function useChecked(selection: Selection, others: readonly { id: string }[]) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  return {
    catalog,
    checked: resolveSelection(
      selection,
      catalog.effects.map((effect) => effect.id),
      others.map((effect) => effect.id),
    ),
  };
}

/**
 * The next step after a card connects: what a write would do, with a link down to the changes
 * and the write button, so a returning user does not scroll past every section to find them.
 */
export function CardNext({
  strings: t,
  session,
  selection,
  imported,
  cardEffects,
  changes,
}: Pick<ChangesSectionProps, 'strings' | 'session' | 'selection' | 'imported' | 'cardEffects' | 'changes'>) {
  const { checked } = useChecked(selection, [...imported, ...cardEffects]);
  const next = changes(session, [...checked]);
  const count =
    next.addModules.length +
    next.removeModules.length +
    next.addEffects.length +
    next.removeEffects.length +
    next.updateEffects.length +
    (next.scriptsOn ? 1 : 0) +
    (next.shutdown === 'same' ? 0 : 1) +
    (next.cleanLegacy ? 1 : 0);
  const lines =
    next.grkit === 'install'
      ? [t.cardNextInstall(__GRKIT_VERSION__)]
      : [
          ...(next.grkit === 'update' ? [t.cardNextUpdate(__GRKIT_VERSION__)] : []),
          ...(count > 0 ? [t.cardNextChanges(count)] : []),
        ];
  if (lines.length === 0) return <p className="status">{t.cardNextNone}</p>;
  return (
    <p className="status">
      {sentences(...lines)} <a href="#package-label">{t.cardNextReview}</a>
    </p>
  );
}

/** The changes from the card to the selection. Before the first change, it needs the catalog. */
export function CardChangesSection({
  strings: t,
  session,
  selection,
  imported,
  cardEffects,
  customizations,
  changes,
  ...rest
}: ChangesSectionProps) {
  const { catalog, checked } = useChecked(selection, [...imported, ...cardEffects]);
  const effects = [...withCustomNames(catalog.effects, customizations), ...imported, ...cardEffects];
  const effectName = (id: string) => effects.find((effect) => effect.id === id)?.name ?? id;
  const moduleName = (id: string) => {
    const module = MODULES.find((item) => item.id === id);
    return module ? t.moduleNames[module.key] : id;
  };
  return (
    <CardChangesView
      strings={t}
      session={session}
      changes={changes(session, [...checked])}
      version={__GRKIT_VERSION__}
      releaseUrl={RELEASE_URL}
      effectCount={checked.size}
      moduleName={moduleName}
      effectName={effectName}
      {...rest}
    />
  );
}

/**
 * The Recipes section with the names of the effects and the effects of the package: the checked
 * ones. Before the first change, it needs the catalog. A preset adds its effect to the checked
 * ones while there is room.
 */
export function RecipesWithEffects({
  selection,
  others,
  filmLook,
  onSelectionChange,
  ...rest
}: Omit<Parameters<typeof RecipesSection>[0], 'effectNames' | 'packageEffects' | 'onAddPreset'> & {
  selection: Selection;
  others: readonly { id: string; name: string }[];
  /** The package has Film Look, so it holds the checked effects. */
  filmLook: boolean;
  onSelectionChange: (selection: Set<string>) => void;
}) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  const all = [...catalog.effects, ...others];
  const checked = resolveSelection(
    selection,
    catalog.effects.map((effect) => effect.id),
    others.map((effect) => effect.id),
  );
  const effectNames = new Map(all.map((effect) => [effectCode(effect.id), effect.name]));
  const packageEffects = new Set(
    filmLook ? all.filter((effect) => checked.has(effect.id)).map((effect) => effectCode(effect.id)) : [],
  );
  function addPreset(recipe: Recipe, effect: string | null) {
    rest.onChange(withPreset(rest.library, recipe));
    if (filmLook && effect && !checked.has(effect) && checked.size < MAX_EFFECTS) {
      onSelectionChange(new Set([...checked, effect]));
    }
  }
  return (
    <RecipesSection {...rest} effectNames={effectNames} packageEffects={packageEffects} onAddPreset={addPreset} />
  );
}

/** The number of checked effects. Before the first change, it needs the catalog. */
export function CheckedCount({ selection, others }: { selection: Selection; others: readonly string[] }) {
  const catalog = use(catalogResource(PREVIEW_TARGET));
  return resolveSelection(
    selection,
    catalog.effects.map((effect) => effect.id),
    others,
  ).size;
}
