import { useRef, useState } from 'react';
import { trackDownload, trackDownloadError } from '../analytics';
import { MAX_EFFECTS } from '../catalog';
import type { Strings } from '../i18n';
import { packageFilename, save, TooManyEffects } from '../package';
import { TransferError } from '../transfer';
import { buildZip, type PackageInput } from './packageBuild';
import type { RecipeLibrary } from '../recipeLibrary';

type Build =
  | { state: 'idle' }
  | { state: 'building'; received: number; retrying: boolean }
  | { state: 'ready' }
  | { state: 'failed'; problem: PackageProblem };

/**
 * Why the page could not make a package: more effects than the camera loads, a site file that did
 * not arrive, or another error, which a new page can fix when the site changed since it loaded.
 */
type PackageProblem = { kind: 'effects'; count: number } | { kind: 'network' } | { kind: 'other' };

export function packageProblem(error: unknown): PackageProblem {
  if (error instanceof TooManyEffects) return { kind: 'effects', count: error.count };
  if (error instanceof TransferError) return { kind: 'network' };
  return { kind: 'other' };
}

/** The text of a package that the page could not make, for the ZIP or for a card write. */
export function packageErrorText(problem: PackageProblem, t: Strings, card: boolean): string {
  switch (problem.kind) {
    case 'effects':
      return t.tooManyLooks(problem.count, MAX_EFFECTS);
    case 'network':
      return card ? t.cardDownloadError : t.buildError;
    case 'other':
      return card ? t.cardPrepareError : t.buildFailed;
  }
}

export function usePackageBuild() {
  const [build, setBuild] = useState<Build>({ state: 'idle' });
  // A newer build or a changed selection makes the result of an older build stale.
  const buildRun = useRef(0);

  function invalidate() {
    buildRun.current += 1;
    setBuild({ state: 'idle' });
  }

  async function download(input: PackageInput, recipeLibrary: Pick<RecipeLibrary, 'packageBytes'>, appBrowser: boolean) {
    const { camera, language, plan } = input;
    buildRun.current += 1;
    const run = buildRun.current;
    setBuild({ state: 'building', received: 0, retrying: false });
    try {
      const { blob, count } = await buildZip(input, recipeLibrary, (received, retrying) => {
        if (run === buildRun.current) setBuild({ state: 'building', received, retrying });
      });
      if (run === buildRun.current) {
        save(blob, packageFilename(__GRKIT_VERSION__, camera.name, new Date()));
        trackDownload(camera, plan, count, language);
        setBuild({ state: 'ready' });
      }
    } catch (error) {
      console.error(error);
      if (run === buildRun.current) {
        trackDownloadError(camera, 'zip', appBrowser, error);
        setBuild({ state: 'failed', problem: packageProblem(error) });
      }
    }
  }

  return { build, invalidate, download };
}
