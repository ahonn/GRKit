import type { ReactElement } from 'react';
import { InstallPage } from './App';
import { loadLastCard } from './cardStore';
import { loadCatalog } from './catalog';
import { migrateCoverScheme } from './customCovers';
import { canWriteCards } from './device';
import { PREVIEW_TARGET } from './generated/site';
import type { Language } from './i18n';
import { loadImports } from './import/store';

function browserStorage(): Storage | null {
  try {
    return localStorage;
  } catch {
    return null;
  }
}

/** The result of `task`, or `fallback` when the store is slow, so it does not hold the page back. */
const soon = <T,>(task: Promise<T>, fallback: T) =>
  Promise.race([task, new Promise<T>((resolve) => setTimeout(() => resolve(fallback), 800))]);

/**
 * The installer with the effects imported and the card connected on an earlier visit. A browser
 * of the film box colors switch before the cover scheme moves its custom covers to a scheme once.
 */
export async function installPage(language: Language): Promise<ReactElement> {
  const [imports, lastCard] = await Promise.all([
    soon(loadImports(), []),
    canWriteCards() ? soon(loadLastCard(), null) : null,
    soon(migrateCoverScheme(browserStorage(), async () => (await loadCatalog(PREVIEW_TARGET)).effects), undefined),
  ]);
  return <InstallPage initialLanguage={language} initialImports={imports} initialCard={lastCard} />;
}
