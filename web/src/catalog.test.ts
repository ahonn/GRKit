import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const catalog = {
  schema: 'grkit-site-effects-v1',
  target: 'gr3-2.10',
  effects: [],
  preview: { input: 'linear-srgb16', shaper: 'srgb', order: 'rgb', size: 2, baseline: 'base.lut' },
};

beforeEach(() => {
  vi.resetModules();
  vi.stubGlobal('document', { baseURI: 'https://grkit.test/' });
});
afterEach(() => {
  vi.unstubAllGlobals();
});

describe('loadCatalog', () => {
  it('keeps a failed request for use() until a retry, and an action requests it again', async () => {
    const fetch = vi
      .fn()
      .mockRejectedValueOnce(new TypeError('offline'))
      .mockRejectedValueOnce(new TypeError('offline'))
      .mockImplementation(async () => Response.json(catalog));
    vi.stubGlobal('fetch', fetch);
    const { catalogResource, loadCatalog, retryCatalogs } = await import('./catalog');

    const failed = catalogResource('gr3-2.10');
    await expect(failed).rejects.toThrow('offline');
    // A render gets the same rejected promise, so its error boundary shows the failure.
    expect(catalogResource('gr3-2.10')).toBe(failed);
    // An action requests the catalog again.
    await expect(loadCatalog('gr3-2.10')).rejects.toThrow('offline');
    retryCatalogs();
    const loaded = catalogResource('gr3-2.10');
    await expect(loaded).resolves.toMatchObject({ target: 'gr3-2.10', lutSize: 2 });
    // A successful request stays cached.
    expect(loadCatalog('gr3-2.10')).toBe(loaded);
    expect(fetch).toHaveBeenCalledTimes(3);
  });
});

describe('dataUrl', () => {
  it('reads the release data in the folder of the release of the page', async () => {
    const { dataUrl, isReleaseFile } = await import('./catalog');
    const url = dataUrl('runtime/gr3-2.10/build.json');
    expect(new URL(url, 'https://grkit.app/').pathname).toBe(`/v/${__GRKIT_VERSION__}/runtime/gr3-2.10/build.json`);
    expect(isReleaseFile(url)).toBe(true);
    expect(isReleaseFile('/assets/grkit_wasm_bg-C0tKvJuR.wasm')).toBe(true);
    expect(isReleaseFile('/v/0.0.1/runtime/gr3-2.10/build.json')).toBe(false);
    expect(isReleaseFile('/runtime/gr3-2.10/build.json')).toBe(false);
  });
});
