import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { expect, it, vi } from 'vitest';
import { CAMERAS } from '../cameras';
import { ALL_MODULES, planModules } from '../modules';
import { save } from '../package';
import { buildZip, type PackageInput } from './packageBuild';
import { usePackageBuild } from './usePackageBuild';

vi.mock('./packageBuild', () => ({ buildZip: vi.fn() }));
vi.mock('../package', () => ({ save: vi.fn(), packageFilename: () => 'GRKit.zip' }));
vi.mock('../analytics', () => ({ trackDownload: vi.fn(), trackDownloadError: vi.fn() }));

// Mount one instance without needing a browser. Observe the actual save boundary.
function builds() {
  let actions!: ReturnType<typeof usePackageBuild>;
  function Host() {
    actions = usePackageBuild();
    return null;
  }
  renderToStaticMarkup(createElement(Host));
  return actions;
}

const input: PackageInput = {
  camera: CAMERAS[0]!, targets: ['gr3-2.10'], language: 'en',
  plan: planModules(ALL_MODULES, 1), selection: null,
  imported: [], cardExtra: [], allImported: [], customizations: new Map(), scheme: 'gray',
};

it('only saves the latest ZIP, even when the previous download finishes last', async () => {
  const { download, invalidate } = builds();
  const recipes = { packageBytes: async () => null };
  let finish!: (value: Awaited<ReturnType<typeof buildZip>>) => void;
  const latest = new Blob(['latest']);
  vi.mocked(buildZip)
    .mockImplementationOnce(() => new Promise((resolve) => { finish = resolve; }))
    .mockResolvedValue({ blob: latest, count: 1 });

  const earlier = download(input, recipes, false);
  await download(input, recipes, false);
  finish({ blob: new Blob(['earlier']), count: 1 });
  await earlier;
  expect(save).toHaveBeenCalledExactlyOnceWith(latest, 'GRKit.zip');
  expect(vi.mocked(save).mock.calls[0]?.[0]).toBe(latest);

  const changed = download(input, recipes, false);
  invalidate();
  await changed;
  expect(save).toHaveBeenCalledTimes(1);
});
