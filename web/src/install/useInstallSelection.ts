import { useState } from 'react';
import { loadCoverScheme, loadCustomizations, saveCoverScheme, saveCustomizations } from '../customCovers';
import { CAMERAS } from '../cameras';
import type { ImportedEffect } from '../catalog';
import { DEFAULT_MODULES, type ModuleKey } from '../modules';
import type { CoverScheme, Customizations } from '../packageCovers';
import { loadSelection, saveSelection, type Selection } from '../selection';
import { browserStorage } from './storage';

/** A card or ZIP can restore these choices without triggering a user edit. */
export function useInstallSelection(initialImports: readonly ImportedEffect[], resetBuild: () => void) {
  const [cameraKey, setCameraKey] = useState(CAMERAS[0]!.key);
  // The ZIP download has no card to read the effects from, so the choice of the last visit
  // comes back.
  const [selection, setSelection] = useState<Selection>(() => loadSelection(browserStorage()));
  const [enabled, setEnabled] = useState<ReadonlySet<ModuleKey>>(DEFAULT_MODULES);
  // Effects fitted from LUTs and native looks read on this page. This browser keeps them for the
  // next visit.
  const [allImported, setImported] = useState<readonly ImportedEffect[]>(initialImports);
  // The names and covers that the user gave site film looks. Without one, a site film look has its
  // site name and the cover of the scheme.
  const [customizations, setCustomizations] = useState<Customizations>(() =>
    loadCustomizations(browserStorage()),
  );
  // The cover scheme of site film looks without a custom cover. A card or a ZIP that the page
  // reads tells it (from its covers); this browser keeps it for downloads.
  const [scheme, setScheme] = useState<CoverScheme>(() => loadCoverScheme(browserStorage()));

  function keepSelection(next: ReadonlySet<string>) {
    setSelection(next);
    saveSelection(browserStorage(), next);
  }

  function changeSelection(next: ReadonlySet<string>) {
    keepSelection(next);
    resetBuild();
  }

  /** Keeps `customs` as the customizations of site film looks. */
  function keepCustomizations(customs: Customizations) {
    setCustomizations(customs);
    saveCustomizations(browserStorage(), customs);
  }

  /** Keeps `next` as the cover scheme. */
  function keepScheme(next: CoverScheme) {
    setScheme(next);
    saveCoverScheme(browserStorage(), next);
  }

  function toggleModule(key: ModuleKey) {
    const next = new Set(enabled);
    if (!next.delete(key)) {
      next.add(key);
    }
    setEnabled(next);
    resetBuild();
  }

  return {
    cameraKey, setCameraKey, selection, keepSelection, changeSelection,
    enabled, setEnabled, toggleModule, allImported, setImported,
    customizations, keepCustomizations, scheme, keepScheme,
  };
}
